//! Windows apps: what is installed, what is open, and their icons.

use serde::Serialize;
use std::{
    path::Path,
    sync::atomic::{AtomicIsize, Ordering},
};
use windows::{
    core::{GUID, HSTRING, PWSTR},
    Win32::{
        Foundation::{BOOL, CloseHandle, HWND, LPARAM, RECT, SIZE, WPARAM},
        Graphics::{
            Dwm::{DwmEnableBlurBehindWindow, DwmGetWindowAttribute, DWMWA_CLOAKED, DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND},
            Gdi::{CreateRectRgn, DeleteObject, GetDC, GetDIBits, GetMonitorInfoW, GetObjectW, MonitorFromWindow, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST},
        },
        System::{
            Com::{CoInitializeEx, CoTaskMemFree, COINIT_APARTMENTTHREADED},
            Threading::{AttachThreadInput, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, TerminateProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE},
        },
        UI::{
            Shell::{
                BHID_EnumItems, IEnumShellItems, IShellItem, IShellItem2, IShellItemImageFactory, SHCreateItemFromParsingName, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
                PropertiesSystem::{IPropertyStore, PSGetPropertyKeyFromName, SHGetPropertyStoreForWindow, PROPERTYKEY},
                SIIGBF_ICONONLY,
            },
            WindowsAndMessaging::*,
        },
    },
};

#[derive(Clone, Debug, Serialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct OpenWindow {
    pub hwnd: isize,
    pub title: String,
    pub exe: String,
    #[serde(skip)]
    pub pid: u32,
}

/// Shell calls need COM on the calling thread. Calling it twice is harmless.
pub fn com() {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

/// Everything in the Start menu, classic programs and Store apps alike.
pub fn installed() -> Vec<AppEntry> {
    com();
    let mut out: Vec<AppEntry> = vec![];
    let _ = (|| -> windows::core::Result<()> {
        unsafe {
            let folder: IShellItem = SHCreateItemFromParsingName(&HSTRING::from("shell:AppsFolder"), None)?;
            let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
            loop {
                let mut slot = [None];
                let mut got = 0;
                if items.Next(&mut slot, Some(&mut got)).is_err() || got == 0 {
                    break;
                }
                let Some(item) = slot[0].take() else { break };
                let (Some(name), Some(id)) = (label(&item, SIGDN_NORMALDISPLAY), label(&item, SIGDN_PARENTRELATIVEPARSING)) else { continue };
                if !is_clutter(&name, &id) && !out.iter().any(|a| a.name == name) {
                    out.push(AppEntry { id, name });
                }
            }
        }
        Ok(())
    })();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

unsafe fn label(item: &IShellItem, kind: SIGDN) -> Option<String> {
    let text: PWSTR = item.GetDisplayName(kind).ok()?;
    let value = text.to_string().ok();
    CoTaskMemFree(Some(text.0 as _));
    value
}

/// Manuals, uninstallers and web links that programs leave in the Start menu.
fn is_clutter(name: &str, id: &str) -> bool {
    let (n, i) = (name.to_lowercase(), id.to_lowercase());
    i.starts_with("http")
        || i.ends_with(".url") || i.ends_with(".html") || i.ends_with(".chm") || i.ends_with(".pdf") || i.ends_with(".txt")
        || i.contains("app.vela.console")
        || ["uninstall", "disinstalla", "readme", "release notes", "documentation", "manual", "faqs", "website", "web site", "license", "what's new", "novità", "command prompt", "odbc"]
            .iter()
            .any(|x| n.contains(x))
}

/// Saves the large icon of a file or of a Start menu app as PNG.
pub fn save_icon(parsing_name: &str, out: &Path) -> bool {
    com();
    unsafe {
        let Ok(factory) = SHCreateItemFromParsingName::<_, _, IShellItemImageFactory>(&HSTRING::from(parsing_name), None) else { return false };
        let Ok(bitmap) = factory.GetImage(SIZE { cx: 256, cy: 256 }, SIIGBF_ICONONLY) else { return false };
        let mut info = BITMAP::default();
        GetObjectW(bitmap, std::mem::size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as _));
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = GetDC(None);
        let lines = GetDIBits(dc, bitmap, 0, h as u32, Some(pixels.as_mut_ptr() as _), &mut header, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bitmap);
        if lines == 0 {
            return false;
        }
        let solid = pixels.chunks_exact(4).all(|p| p[3] == 0);
        for p in pixels.chunks_exact_mut(4) {
            p.swap(0, 2);
            if solid {
                p[3] = 255;
            } else if p[3] > 0 {
                // Windows hands out colours already multiplied by their opacity.
                for i in 0..3 {
                    p[i] = (p[i] as u32 * 255 / p[3] as u32).min(255) as u8;
                }
            }
        }
        if let Some(dir) = out.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        image::RgbaImage::from_raw(w as u32, h as u32, pixels).is_some_and(|img| trim(img).save(out).is_ok())
    }
}

/// Old programs only have a tiny icon, which Windows puts in the middle of a large
/// empty square with a thin frame around it. Keep the icon alone.
fn trim(img: image::RgbaImage) -> image::RgbaImage {
    let (w, h) = img.dimensions();
    let edge = w / 16;
    let inside = img.enumerate_pixels().filter(|(x, y, p)| p[3] > 24 && *x > edge && *y > edge && *x + edge < w && *y + edge < h);
    let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
    for (x, y, _) in inside {
        (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
    }
    let side = (right + 1).saturating_sub(left).max((bottom + 1).saturating_sub(top));
    if w < 128 || side == 0 || side > w * 2 / 5 {
        return img;
    }
    let start = |from: u32, to: u32, max: u32| ((from + to + 1).saturating_sub(side) / 2).min(max - side);
    image::imageops::crop_imm(&img, start(left, right, w), start(top, bottom, h), side, side).to_image()
}

// ---- shortcuts ----------------------------------------------------------------

/// What a shortcut opens. A Store app opens no program: its folder is all there is.
#[derive(Clone, Debug, Default)]
pub struct Link {
    pub target: String,
    pub dir: String,
}

/// A property of a shell item, looked up by its canonical name.
unsafe fn prop(item: &IShellItem2, name: &str) -> Option<String> {
    let mut key = PROPERTYKEY { fmtid: GUID::zeroed(), pid: 0 };
    PSGetPropertyKeyFromName(&HSTRING::from(name), &mut key).ok()?;
    let text = item.GetString(&key).ok()?;
    let value = text.to_string().ok();
    CoTaskMemFree(Some(text.0 as _));
    value
}

/// Follows a shortcut — a Start menu item or the path of a `.lnk` — to what it
/// opens. Only paths that are really on disk are returned.
pub fn resolve(parsing_name: &str) -> Option<Link> {
    com();
    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(parsing_name), None).ok()?;
        if let Some(target) = prop(&item, "System.Link.TargetParsingPath").filter(|t| Path::new(t).is_file()) {
            return Some(Link { target, dir: String::new() });
        }
        // A Store app has no target, only the folder Windows keeps it in.
        let dir = prop(&item, "System.AppUserModel.PackageInstallPath").filter(|d| Path::new(d).is_dir())?;
        Some(Link { target: String::new(), dir })
    }
}

/// Opens a link, a file or a `shell:AppsFolder` item, like a double click.
pub fn open(target: &str) -> bool {
    start(target, "", "")
}

/// Opens a program with arguments, like the uninstall line Windows keeps. The
/// shell asks for the administrator itself when the program needs one.
pub fn open_command(program: &str, args: &str) -> bool {
    start(program, args, "")
}

/// Hands something to Windows to open. An empty folder means Vela's own.
#[cfg(not(feature = "store"))]
fn start(target: &str, args: &str, dir: &str) -> bool {
    use windows::{core::PCWSTR, Win32::UI::Shell::ShellExecuteW};
    com();
    let (target, args, dir) = (HSTRING::from(target), HSTRING::from(args), HSTRING::from(dir));
    let dir = if dir.is_empty() { PCWSTR::null() } else { PCWSTR(dir.as_ptr()) };
    let result = unsafe { ShellExecuteW(None, &HSTRING::from("open"), &target, PCWSTR(args.as_ptr()), dir, SW_SHOWNORMAL) };
    result.0 as usize > 32
}

/// Whatever a Store app starts by itself stays inside its package: Steam and
/// the games would write their saves in a private folder that disappears with
/// Vela. So the desktop is asked to open it, as if the player had clicked there.
/// When there is no desktop to ask, nothing is started at all.
#[cfg(feature = "store")]
pub fn start(target: &str, args: &str, dir: &str) -> bool {
    use windows::{
        core::{Interface, BSTR, VARIANT},
        Win32::{
            System::Com::{CoCreateInstance, IDispatch, IServiceProvider, CLSCTX_LOCAL_SERVER},
            UI::Shell::{IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows, SID_STopLevelBrowser, ShellWindows, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH},
        },
    };
    if !can_open(target) {
        return false;
    }
    com();
    let asked = || -> windows::core::Result<()> {
        unsafe {
            let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
            let mut hwnd = 0;
            let desktop = windows.FindWindowSW(&VARIANT::from(0), &VARIANT::default(), SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
            let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
            let background: IDispatch = browser.QueryActiveShellView()?.GetItemObject(SVGIO_BACKGROUND)?;
            let shell: IShellDispatch2 = background.cast::<IShellFolderViewDual>()?.Application()?.cast()?;
            // What opens may come in front, as it would from Vela itself.
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            shell.ShellExecute(&BSTR::from(target), &VARIANT::from(args), &VARIANT::from(dir), &VARIANT::from("open"), &VARIANT::from(SW_SHOWNORMAL.0))
        }
    };
    asked().is_ok()
}

/// The desktop never says whether it managed to open something, so what surely
/// cannot open is found before asking.
#[cfg(feature = "store")]
fn can_open(target: &str) -> bool {
    match target.split_once(':') {
        Some((drive, _)) if drive.len() == 1 => Path::new(target).exists(),
        Some(("shell", _)) => true,
        Some((scheme, _)) => winreg::RegKey::predef(winreg::enums::HKEY_CLASSES_ROOT).open_subkey(scheme).is_ok_and(|k| k.get_raw_value("URL Protocol").is_ok()),
        None => Path::new(target).exists(),
    }
}

// ---- windows ------------------------------------------------------------------

pub fn windows() -> Vec<OpenWindow> {
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        let list = &mut *(data.0 as *mut Vec<OpenWindow>);
        if let Some(w) = describe(hwnd) {
            list.push(w);
        }
        true.into()
    }
    let mut list: Vec<OpenWindow> = vec![];
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

unsafe fn describe(hwnd: HWND) -> Option<OpenWindow> {
    if !IsWindowVisible(hwnd).as_bool() || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 {
        return None;
    }
    let mut cloaked = 0u32;
    let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
    let mut rect = RECT::default();
    let _ = GetWindowRect(hwnd, &mut rect);
    let small = !IsIconic(hwnd).as_bool() && (rect.right - rect.left < 200 || rect.bottom - rect.top < 150);
    if cloaked != 0 || small {
        return None;
    }
    let mut text = [0u16; 256];
    let len = GetWindowTextW(hwnd, &mut text) as usize;
    let pid = owner(hwnd.0 as isize);
    if len == 0 || pid == std::process::id() {
        return None;
    }
    let exe = process_path(pid)?;
    let name = exe.rsplit('\\').next().unwrap_or_default().to_lowercase();
    if ["textinputhost.exe", "shellexperiencehost.exe", "searchhost.exe", "startmenuexperiencehost.exe", "lockapp.exe"].contains(&name.as_str()) || (name == "explorer.exe" && String::from_utf16_lossy(&text[..len]) == "Program Manager") {
        return None;
    }
    Some(OpenWindow { hwnd: hwnd.0 as isize, title: String::from_utf16_lossy(&text[..len]), exe, pid })
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}

pub fn owner(h: isize) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd(h), Some(&mut pid)) };
    pid
}

/// The slow facts about a window, cached by the controller loop.
#[derive(Clone, Debug, Default)]
pub struct WindowFacts {
    pub window: isize,
    pub owner: u32,
    pub file: String,
    pub fullscreen: bool,
    pub desktop: bool,
}

pub fn facts(window: isize) -> WindowFacts {
    if window == 0 {
        return WindowFacts::default();
    }
    let owner = owner(window);
    let path = process_path(owner).unwrap_or_default();
    let file = path.rsplit('\\').next().unwrap_or_default().to_lowercase();
    WindowFacts { window, owner, file, fullscreen: is_fullscreen(window), desktop: is_desktop(window) }
}

/// Tells the app behind a window. Windows apps all live in the same host
/// program, so for them it is the app's own id; empty when there is none.
pub fn identity(window: isize) -> String {
    let file = facts(window).file;
    if file != "applicationframehost.exe" {
        return file;
    }
    com();
    let id = unsafe {
        let mut key = PROPERTYKEY::default();
        PSGetPropertyKeyFromName(&HSTRING::from("System.AppUserModel.ID"), &mut key)
            .and_then(|_| SHGetPropertyStoreForWindow::<_, IPropertyStore>(hwnd(window)))
            .and_then(|store| store.GetValue(&key))
    };
    id.map(|v| v.to_string()).unwrap_or_default()
}

/// The menus that desktops open over everything: Windows' own and WacOS's.
pub fn is_shell_launcher(file: &str) -> bool {
    matches!(file.strip_suffix(".exe").unwrap_or(file), "wacosshell" | "startmenuexperiencehost" | "searchhost")
}

pub fn is_browser(file: &str) -> bool {
    matches!(file.strip_suffix(".exe").unwrap_or(file), "msedge" | "msedgewebview2" | "chrome" | "firefox" | "brave" | "opera" | "vivaldi")
}

fn desktop(window: HWND) -> bool {
    unsafe {
        let mut class = [0u16; 24];
        let len = GetClassNameW(window, &mut class).max(0) as usize;
        matches!(&String::from_utf16_lossy(&class[..len]).to_lowercase()[..], "progman" | "workerw")
    }
}

pub fn is_desktop(h: isize) -> bool {
    desktop(hwnd(h))
}

/// A closed window is no longer a window; a minimised one still is.
pub fn alive(h: isize) -> bool {
    h != 0 && unsafe { IsWindow(hwnd(h)).as_bool() }
}

/// True when a window covers its whole monitor the way a game does. A maximised
/// window is not enough: it keeps its caption. The desktop covers everything
/// too, but it is nobody's game.
pub fn is_fullscreen(h: isize) -> bool {
    unsafe {
        let window = hwnd(h);
        let mut rect = RECT::default();
        if !GetWindowRect(window, &mut rect).is_ok() {
            return false;
        }
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info).as_bool() {
            return false;
        }
        let m = info.rcMonitor;
        let covers = rect.left <= m.left && rect.top <= m.top && rect.right >= m.right && rect.bottom >= m.bottom;
        let caption = GetWindowLongW(window, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
        covers && !caption && !desktop(window)
    }
}

pub fn monitor(h: isize) -> HMONITOR {
    unsafe { MonitorFromWindow(hwnd(h), MONITOR_DEFAULTTONEAREST) }
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

pub fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// Brings a window to the front. Windows refuses this to background programs
/// unless they share input with the window that is in front now.
pub fn focus(h: isize) -> bool {
    unsafe {
        let target = hwnd(h);
        if !IsWindow(target).as_bool() {
            return false;
        }
        if IsIconic(target).as_bool() {
            let _ = ShowWindowAsync(target, SW_RESTORE);
        }
        if GetForegroundWindow() == target {
            return true;
        }
        let here = GetCurrentThreadId();
        let front = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let joined = front != 0 && front != here && AttachThreadInput(here, front, true).as_bool();
        let _ = BringWindowToTop(target);
        let _ = SetForegroundWindow(target);
        if joined {
            let _ = AttachThreadInput(here, front, false);
        }
        if GetForegroundWindow() != target {
            // An otherwise harmless key release counts as user activity.
            crate::input::nudge();
            let _ = SetForegroundWindow(target);
        }
        GetForegroundWindow() == target
    }
}

/// WebView2's background does not change the host window. Restore the same
/// region Tao uses for transparent windows only while the desktop must show.
pub fn transparent(h: isize, on: bool) {
    unsafe {
        let mut blur = DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE, fEnable: on.into(), ..Default::default() };
        if on {
            blur.dwFlags |= DWM_BB_BLURREGION;
            blur.hRgnBlur = CreateRectRgn(0, 0, -1, -1);
        }
        let _ = DwmEnableBlurBehindWindow(hwnd(h), &blur);
        if on {
            let _ = DeleteObject(blur.hRgnBlur);
        }
    }
}

pub fn set_topmost(h: isize, on: bool) {
    let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe {
        let _ = SetWindowPos(hwnd(h), after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// Asks politely, like the X button. The app can still ask to save.
pub fn close_window(h: isize) -> bool {
    unsafe { PostMessageW(hwnd(h), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() }
}

pub fn kill(pid: u32) -> bool {
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) else { return false };
        let ok = TerminateProcess(process, 1).is_ok();
        let _ = CloseHandle(process);
        ok
    }
}

// ---- coming back ----------------------------------------------------------------

/// Vela opened something in Windows and hid: this is what it remembers while
/// the player is away in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opened {
    /// Who was in front before the opening; landing here is going nowhere.
    pub before: isize,
    /// The windows that were already open, so a fresh one can be told apart.
    pub known: Vec<isize>,
    /// The window we follow, once the opening has brought one up.
    pub follow: Option<isize>,
    /// Milliseconds without the followed window: 0 while it lives.
    pub gone: u64,
    /// Milliseconds spent waiting for the opening to bring anything up.
    pub waited: u64,
    /// Which opening this is: an older watcher gives up when it moves on.
    pub serial: u64,
}

/// What one look at the screen tells the rules. Plain facts, so they can be
/// made up in a test.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// Who is in front: 0 when nobody is.
    pub front: isize,
    /// The one in front is the desktop.
    pub desktop: bool,
    /// The one in front belongs to Vela.
    pub vela: bool,
    /// The one in front was already open before the opening.
    pub old: bool,
    /// The one in front belongs to the app we follow.
    pub same: bool,
    /// The app we follow still has some other window, even a minimised one.
    pub others: bool,
    /// The followed window still exists; minimising is not closing.
    pub alive: bool,
    /// A game is running.
    pub game: bool,
    /// How long since the last look.
    pub ms: u64,
}

/// What the rules say now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    /// Keep watching, following this window from now on.
    Watch(Option<isize>),
    /// The player closed what Vela opened and went nowhere: come back.
    ComeBack,
    /// The player moved on: leave them alone.
    Stay,
}

/// About a second, in case the app replaces the window the player closed.
const GRACE: u64 = 1000;
/// If nothing ever comes up, the opening failed: stop watching.
const PATIENCE: u64 = 8000;
/// An app that was already open comes to the front at once. Later than this, an
/// old window in front is the player going somewhere else.
const AT_ONCE: u64 = 1500;

/// Decides when to come back after an opening, kept apart from the looking so
/// the rules can be tried without Windows: come back only when the one in
/// front is the desktop, nobody, or whoever was there before the opening.
pub fn step(o: &Opened, look: &Look) -> (Plan, Opened) {
    let mut next = o.clone();
    if look.game {
        return (Plan::Stay, next);
    }
    if let Some(w) = o.follow {
        if look.alive {
            next.gone = 0;
            return (Plan::Watch(Some(w)), next);
        }
        next.gone += look.ms;
        // The app may replace the window that just closed. Never the desktop,
        // which shares its program with every Explorer window, and never Vela.
        if look.same && !look.old && !look.desktop && !look.vela && look.front != 0 && look.front != o.before {
            next.follow = Some(look.front);
            next.gone = 0;
            return (Plan::Watch(next.follow), next);
        }
        if next.gone >= GRACE {
            let nowhere = !look.others && (look.front == 0 || look.desktop || look.front == o.before);
            return (if nowhere { Plan::ComeBack } else { Plan::Stay }, next);
        }
        return (Plan::Watch(Some(w)), next);
    }
    next.waited += look.ms;
    if next.waited > PATIENCE {
        return (Plan::Stay, next);
    }
    // Take the window the opening brings to the front.
    if look.front != 0 && !look.desktop && !look.vela && look.front != o.before {
        if look.old && next.waited > AT_ONCE {
            return (Plan::Stay, next);
        }
        next.follow = Some(look.front);
        next.gone = 0;
        return (Plan::Watch(next.follow), next);
    }
    (Plan::Watch(None), next)
}

/// Remembers a window handle that other threads need to read quickly.
#[derive(Default)]
pub struct Handle(AtomicIsize);

impl Handle {
    pub fn set(&self, h: isize) {
        self.0.store(h, Ordering::Relaxed);
    }
    pub fn get(&self) -> isize {
        self.0.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::w;

    /// Run from inside a package: the file must be where every program sees it.
    #[test]
    #[cfg(feature = "store")]
    #[ignore = "opens a program through the desktop"]
    fn what_a_store_app_opens_is_outside_its_package() {
        let out = format!(r"{}\VelaOutside.txt", std::env::var("APPDATA").unwrap());
        assert!(start(r"C:\Windows\System32\cmd.exe", &format!("/c cd > \"{out}\""), r"C:\Windows"));
        assert!(can_open("https://example.org") && can_open("ms-settings:display") && can_open("shell:AppsFolder\\One!App"));
        assert!(!can_open("nobody-has-this:1") && !can_open(r"C:\nothing\here.exe"));
        std::thread::sleep(std::time::Duration::from_secs(2));
    }

    #[test]
    fn small_icons_lose_their_empty_frame() {
        let mut img = image::RgbaImage::new(256, 256);
        for i in 0..256 {
            img.put_pixel(i, 0, image::Rgba([200, 200, 200, 255]));
        }
        for (x, y) in (112..144).flat_map(|x| (112..144).map(move |y| (x, y))) {
            img.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
        }
        let small = trim(img);
        assert_eq!(small.dimensions(), (32, 32));
        assert_eq!(small.get_pixel(0, 0)[0], 255);
        let full = image::RgbaImage::from_pixel(256, 256, image::Rgba([1, 2, 3, 255]));
        assert_eq!(trim(full).width(), 256);
    }

    #[test]
    fn hides_clutter() {
        assert!(is_clutter("Uninstall Node.js", "x"));
        assert!(is_clutter("Node.js website", "https://nodejs.org"));
        assert!(!is_clutter("Spotify", "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"));
        assert!(!is_clutter("Discord", "com.squirrel.Discord.Discord"));
    }

    #[test]
    fn lists_apps_and_icons() {
        let apps = installed();
        assert!(apps.len() > 3, "found {}", apps.len());
        let file = std::env::temp_dir().join("vela-icon-test.png");
        assert!(save_icon(r"C:\Windows\explorer.exe", &file));
        assert!(image::open(&file).unwrap().width() >= 32);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn a_shortcut_that_leads_nowhere_says_nothing() {
        assert!(resolve(r"C:\Vela\no-such-link.lnk").is_none());
        assert!(resolve("shell:AppsFolder\\Vela.NoSuchApp!Nothing").is_none());
    }

    #[test]
    fn the_desktop_is_not_a_game() {
        let Ok(desktop) = (unsafe { FindWindowW(w!("Progman"), None) }) else { return };
        if !desktop.is_invalid() {
            assert!(!is_fullscreen(desktop.0 as isize));
        }
    }

    fn follow_it(o: &Opened, look: &Look) -> Opened {
        step(o, look).1
    }

    /// Looks until the wait is over, so tests need not count single looks.
    fn settle(o: &Opened, look: &Look) -> Plan {
        let (mut plan, mut o) = step(o, look);
        while matches!(plan, Plan::Watch(_)) && o.follow.is_some() && o.gone < GRACE {
            (plan, o) = step(&o, look);
        }
        plan
    }

    #[test]
    fn comes_back_when_the_opened_window_closes() {
        let start = Opened { before: 10, ..Default::default() };
        // The opening brings a window up: follow it.
        let o = follow_it(&start, &Look { front: 20, ms: 250, ..Default::default() });
        assert_eq!(o.follow, Some(20));
        // Minimising is not closing.
        let o = follow_it(&o, &Look { front: 20, alive: true, ms: 250, ..Default::default() });
        assert_eq!(o.gone, 0);
        // Closed, and nobody else took the front: wait, then come back.
        assert_eq!(settle(&o, &Look { desktop: true, ms: 250, ..Default::default() }), Plan::ComeBack);
        // Whoever was in front before the opening is just as good.
        assert_eq!(settle(&o, &Look { front: 10, old: true, ms: 250, ..Default::default() }), Plan::ComeBack);
        // So is nobody at all.
        assert_eq!(settle(&o, &Look { front: 0, ms: 250, ..Default::default() }), Plan::ComeBack);
    }

    #[test]
    fn stays_away_when_the_player_moved_on() {
        let start = Opened { before: 10, ..Default::default() };
        let o = follow_it(&start, &Look { front: 20, ms: 250, ..Default::default() });
        // The opened window closed, but the player is in another one.
        assert_eq!(settle(&o, &Look { front: 30, old: true, ms: 250, ..Default::default() }), Plan::Stay);
        // A new window of another app is the same story.
        assert_eq!(settle(&o, &Look { front: 30, ms: 250, ..Default::default() }), Plan::Stay);
        // And so is a game.
        assert_eq!(settle(&o, &Look { game: true, alive: true, ms: 250, ..Default::default() }), Plan::Stay);
    }

    #[test]
    fn a_replacing_window_of_the_same_app_is_followed() {
        let start = Opened { before: 10, ..Default::default() };
        let o = follow_it(&start, &Look { front: 20, ms: 250, ..Default::default() });
        // The window closed and a fresh one of the same app took its place.
        let (plan, o) = step(&o, &Look { front: 21, same: true, ms: 250, ..Default::default() });
        assert_eq!((plan, o.follow, o.gone), (Plan::Watch(Some(21)), Some(21), 0));
        // A window that was already open is the player moving, not the app.
        let (plan, o) = step(&o, &Look { front: 22, old: true, same: true, ms: 250, ..Default::default() });
        assert_eq!((plan, o.follow), (Plan::Watch(Some(21)), Some(21)));
        let moved = Look { front: 22, old: true, same: true, ms: 250, ..Default::default() };
        assert_eq!(settle(&o, &moved), Plan::Stay);
    }

    #[test]
    fn an_app_with_another_window_is_not_closed() {
        let start = Opened { before: 10, ..Default::default() };
        let o = follow_it(&start, &Look { front: 20, ms: 250, ..Default::default() });
        // The followed window closed, but the app has one more, minimised.
        assert_eq!(settle(&o, &Look { desktop: true, others: true, ms: 250, ..Default::default() }), Plan::Stay);
    }

    #[test]
    fn an_old_window_counts_only_right_after_the_opening() {
        let start = Opened { before: 10, ..Default::default() };
        let old = Look { front: 30, old: true, ms: 250, ..Default::default() };
        // The app was already open: the opening just brings it forward.
        assert_eq!(step(&start, &old).0, Plan::Watch(Some(30)));
        // Seconds later it is the player who went there.
        let late = Opened { waited: AT_ONCE, ..start };
        assert_eq!(step(&late, &old).0, Plan::Stay);
        // A new window is fine however slowly the app starts.
        assert_eq!(step(&late, &Look { old: false, ..old }).0, Plan::Watch(Some(30)));
    }

    #[test]
    fn the_desktop_is_not_a_replacement() {
        let start = Opened { before: 10, ..Default::default() };
        let o = follow_it(&start, &Look { front: 20, ms: 250, ..Default::default() });
        // An Explorer window closed: the desktop has the same program, but it
        // is where the player went nowhere. Come back; do not follow it, or
        // its window would never close and Vela would never return.
        let desktop = Look { desktop: true, same: true, ms: 250, ..Default::default() };
        let (plan, o) = step(&o, &desktop);
        assert_eq!((plan, o.follow), (Plan::Watch(Some(20)), Some(20)));
        assert_eq!(settle(&o, &desktop), Plan::ComeBack);
    }

    #[test]
    fn only_a_window_the_opening_brought_up_is_followed() {
        let o = Opened { before: 10, ..Default::default() };
        // Vela itself, the desktop and whoever was in front are not it.
        for look in [
            Look { front: 10, ms: 250, ..Default::default() },
            Look { front: 7, desktop: true, ms: 250, ..Default::default() },
            Look { front: 8, vela: true, ms: 250, ..Default::default() },
            Look { front: 0, ms: 250, ..Default::default() },
        ] {
            let (plan, next) = step(&o, &look);
            assert_eq!((plan, next.follow), (Plan::Watch(None), None));
        }
        // Nothing ever comes up: the opening failed, stop watching.
        let given_up = Opened { before: 10, waited: PATIENCE, ..Default::default() };
        assert_eq!(step(&given_up, &Look { front: 20, ms: 250, ..Default::default() }).0, Plan::Stay);
    }
}
