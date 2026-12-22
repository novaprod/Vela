# Builds the package for the Microsoft Store. Microsoft signs it when it is published.
# The names of the package come from src-tauri/store/identity.json, copied from
# Partner Center (Product identity). Without that file, a package only for testing is made.
[CmdletBinding()]
param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $version = (Get-Content 'src-tauri/tauri.conf.json' -Raw | ConvertFrom-Json).version
    $kit = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/10.*/x64/makeappx.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if (!$kit) { throw 'The Windows SDK is missing.' }
    $test = !(Test-Path 'src-tauri/store/identity.json')
    $identity = if ($test) { [pscustomobject]@{ Name = 'Vela.Test'; Publisher = 'CN=Vela Test'; PublisherDisplayName = 'Vela contributors'; DisplayName = 'Vela (test)' } }
                else { Get-Content 'src-tauri/store/identity.json' -Raw -Encoding UTF8 | ConvertFrom-Json }

    if (!$SkipBuild) {
        # Without this, the program carries the name of the Windows user who built it.
        $env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
        & ./node_modules/.bin/tauri.cmd build --no-bundle -- --no-default-features --features store
        if ($LASTEXITCODE) { throw 'The build failed.' }
        New-Item -ItemType Directory -Force 'src-tauri/target/store' | Out-Null
        Copy-Item 'src-tauri/target/release/Vela.exe' 'src-tauri/target/store/Vela.exe' -Force
    }
    $exe = "$PWD/src-tauri/target/store/Vela.exe"
    $program = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($exe))
    if ($program.IndexOf($env:USERNAME, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw 'The program contains the name of the Windows user.' }
    if ($program.Contains('releases/latest/download/latest.json') -and $program.Contains('minisign')) { throw 'The updater is still in the program: the Store has to update it.' }

    $layout = "$PWD/src-tauri/target/store/layout"
    if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
    New-Item -ItemType Directory -Force "$layout/Assets" | Out-Null
    Copy-Item $exe $layout

    $manifest = Get-Content 'src-tauri/store/AppxManifest.xml' -Raw -Encoding UTF8
    $words = @{ Name = $identity.Name; Publisher = $identity.Publisher; PublisherDisplayName = $identity.PublisherDisplayName; DisplayName = $identity.DisplayName; Version = "$version.0" }
    foreach ($word in $words.Keys) { $manifest = $manifest.Replace("{$word}", [Security.SecurityElement]::Escape($words[$word])) }
    [IO.File]::WriteAllText("$layout/AppxManifest.xml", $manifest)

    # Every size Windows asks for, from the one icon of Vela.
    Add-Type -AssemblyName System.Drawing
    $icon = [Drawing.Image]::FromFile("$PWD/src-tauri/icons/icon.png")
    function Save-Logo([string]$Name, [int]$Width, [int]$Height, [double]$Fill) {
        $image = New-Object Drawing.Bitmap $Width, $Height
        $draw = [Drawing.Graphics]::FromImage($image)
        $draw.InterpolationMode = 'HighQualityBicubic'; $draw.PixelOffsetMode = 'HighQuality'
        $side = [int]([Math]::Min($Width, $Height) * $Fill)
        $draw.DrawImage($icon, [int](($Width - $side) / 2), [int](($Height - $side) / 2), $side, $side)
        $image.Save("$layout/Assets/$Name.png", [Drawing.Imaging.ImageFormat]::Png)
        $draw.Dispose(); $image.Dispose()
    }
    foreach ($scale in 100, 125, 150, 200, 400) {
        $by = { param($n) [int][Math]::Ceiling($n * $scale / 100) }
        Save-Logo "StoreLogo.scale-$scale" (& $by 50) (& $by 50) 1
        Save-Logo "Square44x44Logo.scale-$scale" (& $by 44) (& $by 44) 1
        Save-Logo "Square150x150Logo.scale-$scale" (& $by 150) (& $by 150) 0.6
        Save-Logo "Wide310x150Logo.scale-$scale" (& $by 310) (& $by 150) 0.6
    }
    foreach ($size in 16, 24, 32, 48, 256) {
        foreach ($form in '', '_altform-unplated', '_altform-lightunplated') { Save-Logo "Square44x44Logo.targetsize-$size$form" $size $size 1 }
    }
    $icon.Dispose()

    $tools = $kit.DirectoryName
    $config = "$PWD/src-tauri/target/store/priconfig.xml"
    & "$tools/makepri.exe" createconfig /cf $config /dq en-US /o | Out-Null
    # One package holds every size: without this they would be left out of its index.
    $rules = [xml](Get-Content $config -Raw)
    [void]$rules.resources.RemoveChild($rules.resources.packaging)
    $rules.Save($config)
    & "$tools/makepri.exe" new /pr $layout /cf $config /mn "$layout/AppxManifest.xml" /of "$layout/resources.pri" /o | Out-Null
    if ($LASTEXITCODE) { throw 'The images could not be indexed.' }
    $package = "$PWD/src-tauri/target/store/Vela_${version}_x64.msix"
    & "$tools/makeappx.exe" pack /d $layout /p $package /o | Out-Null
    if ($LASTEXITCODE) { throw 'The package is not valid.' }
    $what = if ($test) { 'TEST package, not for the Store' } else { 'package for the Store' }
    Write-Output "Vela $version, ${what}: $package"
} finally {
    Pop-Location
}
