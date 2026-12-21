# Builds, signs and checks the installer, then uploads it to a draft release.
# ./Prepare-Release.ps1 -BuildOnly   stops before the upload
[CmdletBinding()]
param([string]$Title, [string]$Notes = 'See CHANGELOG.md for what is new.', [switch]$BuildOnly)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $repo = 'novaprod/Vela'
    $version = (Get-Content 'src-tauri/tauri.conf.json' -Raw | ConvertFrom-Json).version
    $tag = "v$version"
    if (!$Title) { $Title = "Vela $version" }
    $key = Join-Path $env:USERPROFILE '.tauri/vela-updater.key'
    if (!(Test-Path -LiteralPath $key)) { throw 'The Vela signing key is missing.' }
    $env:TAURI_SIGNING_PRIVATE_KEY = $key
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''
    # Without this, the program carries the name of the Windows user who built it.
    $env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
    & ./node_modules/.bin/tauri.cmd build
    if ($LASTEXITCODE) { throw 'The build failed.' }
    $program = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes("$PWD/src-tauri/target/release/vela.exe"))
    if ($program.IndexOf($env:USERNAME, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw 'The program contains the name of the Windows user.' }
    $dir = 'src-tauri/target/release/bundle/nsis'
    $src = "$dir/Vela_${version}_x64-setup.exe"
    $asset = @{
        url = "https://github.com/$repo/releases/download/$tag/Vela-Setup.exe"
        signature = (Get-Content "$src.sig" -Raw).Trim()
    }
    Copy-Item $src "$dir/Vela-Setup.exe" -Force
    $manifest = @{ version = $version; platforms = @{'windows-x86_64' = $asset} }
    [IO.File]::WriteAllText("$PWD/$dir/latest.json", ($manifest | ConvertTo-Json -Depth 4))
    if ($BuildOnly) { Write-Output "Vela $version is ready in $dir"; return }
    gh release create $tag "$dir/Vela-Setup.exe" "$dir/latest.json" --repo $repo --draft --title $Title --notes $Notes
    if ($LASTEXITCODE) { throw 'The draft release could not be created on GitHub.' }
} finally {
    Pop-Location
}
