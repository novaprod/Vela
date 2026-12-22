//! The parts of Windows a console player needs: sound, screen, power, network.

use serde::{Deserialize, Serialize};
use std::{
    ffi::c_void,
    os::windows::process::CommandExt,
    process::Command,
    sync::{Mutex, OnceLock},
};
#[cfg(feature = "store")]
use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows::{
    core::{s, Interface, GUID, HRESULT, HSTRING, PCWSTR},
    Win32::{
        Devices::{
            Display::{DestroyPhysicalMonitors, GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR, GetVCPFeatureAndVCPFeatureReply, SetVCPFeature, PHYSICAL_MONITOR},
            FunctionDiscovery::PKEY_Device_FriendlyName,
        },
        Foundation::{FILETIME, POINT},
        Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY},
        Media::Audio::{eConsole, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE},
        Networking::NetworkListManager::{INetworkListManager, NetworkListManager},
        System::{
            Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ},
            LibraryLoader::{GetProcAddress, LoadLibraryA},
            Power::{GetSystemPowerStatus, SetSuspendState, SYSTEM_POWER_STATUS},
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::GetSystemTimes,
        },
    },
};

type Res<T> = Result<T, String>;
fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// ---- sound --------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Sound {
    pub level: u8,
    pub muted: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Output {
    pub id: String,
    pub name: String,
    pub active: bool,
}

fn devices() -> Res<IMMDeviceEnumerator> {
    crate::apps::com();
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(text)
}

fn endpoint() -> Res<IAudioEndpointVolume> {
    unsafe { devices()?.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| d.Activate(CLSCTX_ALL, None)) }.map_err(text)
}

pub fn sound() -> Res<Sound> {
    let e = endpoint()?;
    unsafe {
        Ok(Sound { level: (e.GetMasterVolumeLevelScalar().map_err(text)? * 100.0).round() as u8, muted: e.GetMute().map_err(text)?.as_bool() })
    }
}

pub fn set_sound(level: Option<u8>, muted: Option<bool>) -> Res<Sound> {
    let e = endpoint()?;
    unsafe {
        if let Some(level) = level {
            e.SetMasterVolumeLevelScalar(level.min(100) as f32 / 100.0, std::ptr::null()).map_err(text)?;
        }
        // Moving the slider also turns the sound back on.
        if let Some(muted) = muted.or(level.map(|_| false)) {
            e.SetMute(muted, std::ptr::null()).map_err(text)?;
        }
    }
    sound()
}

pub fn outputs() -> Res<Vec<Output>> {
    let all = devices()?;
    unsafe {
        let id_of = |d: &windows::Win32::Media::Audio::IMMDevice| -> Res<String> {
            let raw = d.GetId().map_err(text)?;
            let id = raw.to_string().map_err(text);
            CoTaskMemFree(Some(raw.0 as _));
            id
        };
        let current = all.GetDefaultAudioEndpoint(eRender, eConsole).map_err(text).and_then(|d| id_of(&d)).unwrap_or_default();
        let list = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).map_err(text)?;
        let mut out = vec![];
        for i in 0..list.GetCount().map_err(text)? {
            let Ok(device) = list.Item(i) else { continue };
            let id = id_of(&device)?;
            let name = device.OpenPropertyStore(STGM_READ).and_then(|p| p.GetValue(&PKEY_Device_FriendlyName)).map(|v| v.to_string()).unwrap_or_default();
            out.push(Output { active: id == current, id, name });
        }
        Ok(out)
    }
}

/// Windows has no public call for this. Sound control panels all use the same
/// internal interface, whose 14th entry is SetDefaultEndpoint.
pub fn set_output(id: &str) -> Res<()> {
    const CLASS: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    if !outputs()?.iter().any(|o| o.id == id) {
        return Err("unknown output".into());
    }
    type SetDefault = unsafe extern "system" fn(*mut c_void, PCWSTR, u32) -> HRESULT;
    let id = HSTRING::from(id);
    unsafe {
        let object: windows::core::IUnknown = CoCreateInstance(&CLASS, None, CLSCTX_ALL).map_err(text)?;
        let mut raw: *mut c_void = std::ptr::null_mut();
        object.query(&CONFIG, &mut raw).ok().map_err(text)?;
        let config = windows::core::IUnknown::from_raw(raw);
        let table = *(config.as_raw() as *const *const *const c_void);
        let set: SetDefault = std::mem::transmute(*table.add(13));
        for role in 0..3 {
            set(config.as_raw(), PCWSTR(id.as_ptr()), role).ok().map_err(text)?;
        }
    }
    Ok(())
}

// ---- brightness -------------------------------------------------------------------

/// Monitors and TVs on a cable (DDC/CI). `None` when the screen does not answer.
fn external(set: Option<u8>) -> Option<u8> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut count = 0;
        GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count).ok()?;
        let mut list = vec![PHYSICAL_MONITOR::default(); count as usize];
        GetPhysicalMonitorsFromHMONITOR(monitor, &mut list).ok()?;
        let mut result = None;
        for m in &list {
            let (mut now, mut max) = (0, 0);
            if GetVCPFeatureAndVCPFeatureReply(m.hPhysicalMonitor, 0x10, None, &mut now, Some(&mut max)) == 0 || max == 0 {
                continue;
            }
            if let Some(v) = set {
                now = v.min(100) as u32 * max / 100;
                if SetVCPFeature(m.hPhysicalMonitor, 0x10, now) == 0 {
                    continue;
                }
            }
            result = Some((now * 100 / max) as u8);
            break;
        }
        let _ = DestroyPhysicalMonitors(&list);
        result
    }
}

#[derive(Deserialize)]
#[serde(rename = "WmiMonitorBrightness", rename_all = "PascalCase")]
struct PanelLevel {
    current_brightness: u8,
}
#[derive(Deserialize)]
#[serde(rename = "WmiMonitorBrightnessMethods")]
struct PanelMethods {
    #[serde(rename = "__Path")]
    path: String,
}
#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct PanelSet {
    timeout: u32,
    brightness: u8,
}

/// Laptop and handheld screens.
fn built_in(set: Option<u8>) -> Option<u8> {
    let com = wmi::COMLibrary::without_security().unwrap_or_else(|_| unsafe { wmi::COMLibrary::assume_initialized() });
    let wmi = wmi::WMIConnection::with_namespace_path("root\\WMI", com).ok()?;
    if let Some(v) = set {
        let methods: Vec<PanelMethods> = wmi.query().ok()?;
        let target = methods.first()?;
        wmi.exec_instance_method::<PanelMethods, _, ()>("WmiSetBrightness", &target.path, PanelSet { timeout: 0, brightness: v.min(100) }).ok()?;
        return Some(v.min(100));
    }
    let levels: Vec<PanelLevel> = wmi.query().ok()?;
    levels.first().map(|l| l.current_brightness)
}

/// Screens answer slowly, so only one request runs at a time.
pub fn brightness(set: Option<u8>) -> Option<u8> {
    static TURN: Mutex<Option<bool>> = Mutex::new(None);
    let mut uses_panel = TURN.lock().unwrap();
    match *uses_panel {
        Some(true) => built_in(set),
        Some(false) => external(set),
        None => {
            // A laptop with a monitor attached as main screen should dim that monitor.
            if let Some(v) = external(set) {
                *uses_panel = Some(false);
                return Some(v);
            }
            let v = built_in(set)?;
            *uses_panel = Some(true);
            Some(v)
        }
    }
}

// ---- status -----------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub battery: Option<u8>,
    pub charging: bool,
    pub online: bool,
}

pub fn status() -> Status {
    crate::apps::com();
    let mut p = SYSTEM_POWER_STATUS::default();
    let ok = unsafe { GetSystemPowerStatus(&mut p) }.is_ok();
    let online = unsafe { CoCreateInstance::<_, INetworkListManager>(&NetworkListManager, None, CLSCTX_ALL).and_then(|n| n.IsConnectedToInternet()) };
    Status {
        // 128 means "no battery", as on a desktop.
        battery: (ok && p.BatteryFlag & 128 == 0 && p.BatteryLifePercent <= 100).then_some(p.BatteryLifePercent),
        charging: p.ACLineStatus == 1,
        online: online.map(|v| v.as_bool()).unwrap_or(true),
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Perf {
    pub cpu: u8,
    pub ram: u8,
    pub ram_gb: f32,
    /// NVIDIA cards only, for now.
    pub gpu: Option<u8>,
    pub gpu_temp: Option<u32>,
}

pub fn perf() -> Perf {
    static LAST: Mutex<(u64, u64)> = Mutex::new((0, 0));
    let mut out = Perf::default();
    unsafe {
        let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
            let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
            // Kernel time already includes idle time.
            let (idle, total) = (n(idle), n(kernel) + n(user));
            let mut last = LAST.lock().unwrap();
            let (di, dt) = (idle - last.0, total - last.1);
            *last = (idle, total);
            if dt > 0 {
                out.cpu = (100 - (di * 100 / dt).min(100)) as u8;
            }
        }
        let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if GlobalMemoryStatusEx(&mut m).is_ok() {
            out.ram = m.dwMemoryLoad as u8;
            out.ram_gb = (m.ullTotalPhys - m.ullAvailPhys) as f32 / 1073741824.0;
        }
    }
    if let Some(gpu) = Nvidia::get() {
        (out.gpu, out.gpu_temp) = gpu.read();
    }
    out
}

struct Nvidia {
    device: usize,
    load: unsafe extern "C" fn(usize, *mut [u32; 2]) -> i32,
    temp: unsafe extern "C" fn(usize, u32, *mut u32) -> i32,
}

impl Nvidia {
    fn get() -> Option<&'static Nvidia> {
        static CARD: OnceLock<Option<Nvidia>> = OnceLock::new();
        CARD.get_or_init(|| unsafe {
            let lib = LoadLibraryA(s!("nvml.dll")).ok()?;
            let init: unsafe extern "C" fn() -> i32 = std::mem::transmute(GetProcAddress(lib, s!("nvmlInit_v2"))?);
            let find: unsafe extern "C" fn(u32, *mut usize) -> i32 = std::mem::transmute(GetProcAddress(lib, s!("nvmlDeviceGetHandleByIndex_v2"))?);
            let mut device = 0;
            if init() != 0 || find(0, &mut device) != 0 {
                return None;
            }
            Some(Nvidia {
                device,
                load: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(usize, *mut [u32; 2]) -> i32>(GetProcAddress(lib, s!("nvmlDeviceGetUtilizationRates"))?),
                temp: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(usize, u32, *mut u32) -> i32>(GetProcAddress(lib, s!("nvmlDeviceGetTemperature"))?),
            })
        })
        .as_ref()
    }
    fn read(&self) -> (Option<u8>, Option<u32>) {
        let (mut load, mut temp) = ([0u32; 2], 0);
        unsafe {
            let a = (self.load)(self.device, &mut load) == 0;
            let b = (self.temp)(self.device, 0, &mut temp) == 0;
            (a.then_some(load[0] as u8), b.then_some(temp))
        }
    }
}

// ---- power and settings ---------------------------------------------------------------

pub fn power(action: &str) -> Res<()> {
    let shutdown = |args: &[&str]| {
        const NO_WINDOW: u32 = 0x0800_0000;
        Command::new("shutdown.exe").args(args).creation_flags(NO_WINDOW).spawn().map(drop).map_err(text)
    };
    match action {
        "sleep" => {
            // Called from a helper thread: it returns only when the PC wakes up.
            std::thread::spawn(|| unsafe {
                let _ = SetSuspendState(false, false, false);
            });
            Ok(())
        }
        "restart" => shutdown(&["/r", "/t", "0"]),
        "shutdown" => shutdown(&["/s", "/hybrid", "/t", "0"]),
        _ => Err("unknown action".into()),
    }
}

/// Only these pages of Windows Settings can be opened from the interface.
pub fn settings_page(page: &str) -> Option<&'static str> {
    Some(match page {
        "wifi" => "ms-settings:network-wifi",
        "bluetooth" => "ms-settings:bluetooth",
        "display" => "ms-settings:display",
        "sound" => "ms-settings:sound",
        "update" => "ms-settings:windowsupdate",
        "storage" => "ms-settings:storagesense",
        "uninstall" => "ms-settings:appsfeatures",
        "gamebar" => "ms-settings:gaming-gamebar",
        _ => return None,
    })
}

const GAME_BAR: &str = r"Software\Microsoft\GameBar";

/// Whether Windows also opens the Xbox Game Bar with the Home button.
pub fn game_bar_uses_guide() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(GAME_BAR)
        .and_then(|k| k.get_value::<u32, _>("UseNexusForGameBarEnabled"))
        .map(|v| v != 0)
        .unwrap_or(true)
}

/// A Store app cannot change this for the rest of Windows, only for itself: the
/// player turns it off on the page of Windows Settings that has it.
#[cfg(feature = "store")]
pub fn set_game_bar_uses_guide(_: bool) -> Res<()> {
    Err("windows".into())
}

#[cfg(not(feature = "store"))]
pub fn set_game_bar_uses_guide(on: bool) -> Res<()> {
    let (key, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(GAME_BAR).map_err(text)?;
    key.set_value("UseNexusForGameBarEnabled", &(on as u32)).map_err(text)
}

/// Starts Vela with Windows, as a startup app of its package. The player can
/// also turn it off in Windows Settings, and then only Windows turns it back on.
#[cfg(feature = "store")]
pub fn set_autostart(args: Option<&str>) -> Res<()> {
    let task = StartupTask::GetAsync(&HSTRING::from("Vela")).and_then(|t| t.get()).map_err(text)?;
    match args {
        // Windows says no without an error when the player turned it off there.
        Some(_) => match task.RequestEnableAsync().and_then(|t| t.get()).map_err(text)? {
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy => Ok(()),
            _ => Err("startup".into()),
        },
        None => task.Disable().map_err(text),
    }
}

/// Windows started Vela at login. A startup app of a package gets no arguments.
#[cfg(feature = "store")]
pub fn started_at_login() -> bool {
    use windows::ApplicationModel::{Activation::ActivationKind, AppInstance};
    AppInstance::GetActivatedEventArgs().and_then(|a| a.Kind()).is_ok_and(|k| k == ActivationKind::StartupTask)
}

/// Starts Vela with Windows. `None` removes it.
#[cfg(not(feature = "store"))]
pub fn set_autostart(args: Option<&str>) -> Res<()> {
    let (key, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run").map_err(text)?;
    match args {
        Some(args) => {
            let exe = std::env::current_exe().map_err(text)?;
            key.set_value("Vela", &format!("\"{}\" {args}", exe.display()).trim().to_string()).map_err(text)
        }
        None => match key.delete_value("Vela") {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(text(e)),
            _ => Ok(()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run from inside an installed package: only there Windows knows the task.
    #[test]
    #[cfg(feature = "store")]
    #[ignore = "changes the startup apps of the package"]
    fn a_store_app_starts_with_windows_only_when_asked() {
        let state = || StartupTask::GetAsync(&HSTRING::from("Vela")).unwrap().get().unwrap().State().unwrap();
        set_autostart(Some("--background")).unwrap();
        assert_eq!(state(), StartupTaskState::Enabled);
        set_autostart(None).unwrap();
        assert_eq!(state(), StartupTaskState::Disabled);
        assert!(!started_at_login());
    }

    #[test]
    #[ignore = "reads this computer"]
    fn show_system() {
        println!("{:?}\n{:?}\n{:?}\nbrightness {:?}", sound(), outputs(), status(), brightness(None));
        perf();
        std::thread::sleep(std::time::Duration::from_millis(300));
        println!("{:?} game bar {}", perf(), game_bar_uses_guide());
    }
}
