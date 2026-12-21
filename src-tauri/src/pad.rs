//! Controllers. Xbox-style pads are read through XInput (with the hidden Home
//! button), DualShock 4 and DualSense directly over USB or Bluetooth.

use crate::{apps, focus, input, App};
use serde::Serialize;
use std::{
    sync::{atomic::Ordering, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::{s, PCSTR},
    Win32::{
        System::LibraryLoader::{GetProcAddress, LoadLibraryA},
        UI::Input::XboxController::{XInputGetBatteryInformation, XInputSetState, BATTERY_DEVTYPE_GAMEPAD, XINPUT_BATTERY_INFORMATION, XINPUT_VIBRATION},
    },
};

pub const UP: u32 = 1;
pub const DOWN: u32 = 1 << 1;
pub const LEFT: u32 = 1 << 2;
pub const RIGHT: u32 = 1 << 3;
pub const MENU: u32 = 1 << 4;
pub const VIEW: u32 = 1 << 5;
pub const L3: u32 = 1 << 6;
pub const R3: u32 = 1 << 7;
pub const L1: u32 = 1 << 8;
pub const R1: u32 = 1 << 9;
pub const GUIDE: u32 = 1 << 10;
pub const A: u32 = 1 << 12;
pub const B: u32 = 1 << 13;
pub const X: u32 = 1 << 14;
pub const Y: u32 = 1 << 15;
pub const L2: u32 = 1 << 16;
pub const R2: u32 = 1 << 17;

const NAMES: [(u32, &str); 16] = [
    (UP, "up"), (DOWN, "down"), (LEFT, "left"), (RIGHT, "right"), (A, "a"), (B, "b"), (X, "x"), (Y, "y"),
    (L1, "l1"), (R1, "r1"), (L2, "l2"), (R2, "r2"), (MENU, "menu"), (VIEW, "view"), (L3, "l3"), (R3, "r3"),
];
pub const ARROWS: u32 = UP | DOWN | LEFT | RIGHT;

/// One reading. Sticks go from -1 to 1, with up and right positive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct State {
    pub buttons: u32,
    pub left: (f32, f32),
    pub right: (f32, f32),
    pub l2: f32,
    pub r2: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Info {
    pub connected: bool,
    /// Which symbols to draw: "xbox" or "playstation".
    pub kind: &'static str,
    /// Percent, when the pad tells.
    pub battery: Option<u8>,
}

// ---- Xbox-style -------------------------------------------------------------

#[repr(C)]
#[derive(Default)]
struct Raw {
    packet: u32,
    buttons: u16,
    lt: u8,
    rt: u8,
    lx: i16,
    ly: i16,
    rx: i16,
    ry: i16,
    _pad: u32,
}

struct XInput {
    read: unsafe extern "system" fn(u32, *mut Raw) -> u32,
    online: [bool; 4],
    retry: Instant,
    active: u32,
}

impl XInput {
    fn new() -> Option<Self> {
        unsafe {
            let lib = LoadLibraryA(s!("xinput1_4.dll")).ok()?;
            // Number 100 is XInputGetState plus the Home button.
            let read = GetProcAddress(lib, PCSTR(100 as *const u8)).or_else(|| GetProcAddress(lib, s!("XInputGetState")))?;
            Some(Self { read: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(u32, *mut Raw) -> u32>(read), online: [true; 4], retry: Instant::now(), active: 0 })
        }
    }

    fn poll(&mut self) -> Option<State> {
        // Asking for a pad that is not there is slow, so only do it now and then.
        if self.retry.elapsed() > Duration::from_millis(900) {
            self.retry = Instant::now();
            self.online = [true; 4];
        }
        let mut out: Option<State> = None;
        for slot in 0..4u32 {
            if !self.online[slot as usize] {
                continue;
            }
            let mut raw = Raw::default();
            if unsafe { (self.read)(slot, &mut raw) } != 0 {
                self.online[slot as usize] = false;
                continue;
            }
            let axis = |v: i16| (v as f32 / 32767.0).clamp(-1.0, 1.0);
            let state = State {
                buttons: raw.buttons as u32 | if raw.lt > 110 { L2 } else { 0 } | if raw.rt > 110 { R2 } else { 0 },
                left: (axis(raw.lx), axis(raw.ly)),
                right: (axis(raw.rx), axis(raw.ry)),
                l2: raw.lt as f32 / 255.0,
                r2: raw.rt as f32 / 255.0,
            };
            if out.is_none() || busy(&state) {
                self.active = slot;
                out = Some(state);
            }
        }
        out
    }

    fn battery(&self) -> Option<u8> {
        let mut info = XINPUT_BATTERY_INFORMATION::default();
        let ok = unsafe { XInputGetBatteryInformation(self.active, BATTERY_DEVTYPE_GAMEPAD, &mut info) } == 0;
        // 2 and 3 are real batteries; wired pads and unknown ones have no level.
        (ok && matches!(info.BatteryType.0, 2 | 3)).then(|| [5, 30, 65, 100][(info.BatteryLevel.0 as usize).min(3)])
    }
}

fn mapped_state(r: windows::Gaming::Input::GamepadReading) -> State {
    use windows::Gaming::Input::GamepadButtons as Key;
    let mut buttons = 0;
    for (key, bit) in [
        (Key::A, A), (Key::B, B), (Key::X, X), (Key::Y, Y),
        (Key::Menu, MENU), (Key::View, VIEW), (Key::LeftShoulder, L1), (Key::RightShoulder, R1),
        (Key::DPadUp, UP), (Key::DPadDown, DOWN), (Key::DPadLeft, LEFT), (Key::DPadRight, RIGHT),
        (Key::LeftThumbstick, L3), (Key::RightThumbstick, R3),
    ] {
        if r.Buttons.0 & key.0 != 0 { buttons |= bit; }
    }
    if r.LeftTrigger > 0.43 { buttons |= L2; }
    if r.RightTrigger > 0.43 { buttons |= R2; }
    State {
        buttons,
        left: (r.LeftThumbstickX as f32, r.LeftThumbstickY as f32),
        right: (r.RightThumbstickX as f32, r.RightThumbstickY as f32),
        l2: r.LeftTrigger as f32, r2: r.RightTrigger as f32,
    }
}

fn busy(s: &State) -> bool {
    s.buttons != 0 || [s.left.0, s.left.1, s.right.0, s.right.1].iter().any(|v| v.abs() > 0.4)
}

// ---- vibration --------------------------------------------------------------

/// At most one selection tick in this many milliseconds: holding a direction
/// must never turn into a buzz.
const TICK_GAP: u64 = 70;
/// Ticks closer than this come from a fast scroll and feel lighter.
const FAST_GAP: u64 = 140;

/// The tiny ticks that follow the selection. Kept pure so its timing can be tested.
#[derive(Default)]
struct Ticks {
    last: Option<u64>,
}

impl Ticks {
    /// The tick's strength at `now`, or None inside the gap.
    fn at(&mut self, now: u64, strength: f32) -> Option<f32> {
        let gap = self.last.map_or(u64::MAX, |last| now.saturating_sub(last));
        if gap < TICK_GAP {
            return None;
        }
        self.last = Some(now);
        Some(if gap < FAST_GAP { strength * 0.55 } else { strength })
    }
}

/// A vibration asked for by the interface, waiting for the pad loop.
struct Ask {
    strength: f32,
    ms: u64,
    tick: bool,
}

static ASK: Mutex<Option<Ask>> = Mutex::new(None);

/// How hard a pulse is felt at the player's level: 0.5 is what Vela always did,
/// and a level above zero is never too faint to notice.
pub fn felt(strength: f32, level: f32) -> f32 {
    if level <= 0.0 { 0.0 } else { (strength * level.min(1.0) * 2.0).clamp(0.08, 1.0) }
}

/// Asks the pad loop for a short pulse; other threads never wait on the motors.
pub fn rumble(strength: f32, ms: u64, tick: bool) {
    let mut ask = ASK.lock().unwrap();
    // A tick never takes the place of a firmer pulse still waiting.
    if !(tick && ask.as_ref().is_some_and(|a| !a.tick)) {
        *ask = Some(Ask { strength, ms, tick });
    }
}

fn motors(level: f32) {
    let power = (level.clamp(0.0, 1.0) * 65535.0) as u16;
    let shake = XINPUT_VIBRATION { wLeftMotorSpeed: power / 2, wRightMotorSpeed: power };
    for slot in 0..4 {
        unsafe { XInputSetState(slot, &shake) };
    }
}

/// Plays the asked pulses from the pad loop, so no thread is made for each
/// vibration. Without an Xbox-style pad the motors stay still.
#[derive(Default)]
struct Vibrator {
    ticks: Ticks,
    /// When the pulse now playing ends, if the motors are on.
    until: Option<u64>,
}

impl Vibrator {
    fn step(&mut self, connected: bool, now: u64) {
        if self.until.is_some_and(|end| now >= end) {
            self.until = None;
            motors(0.0);
        }
        let ask = ASK.lock().unwrap().take();
        if !connected {
            // No pad to feel it: drop requests and leave the motors still.
            if self.until.take().is_some() {
                motors(0.0);
            }
            return;
        }
        let Some(ask) = ask else { return };
        if ask.tick {
            // A tick never cuts a firmer pulse short.
            if self.until.is_some() {
                return;
            }
            let Some(level) = self.ticks.at(now, ask.strength) else { return };
            self.play(level, ask.ms, now);
        } else {
            self.play(ask.strength, ask.ms, now);
        }
    }

    fn play(&mut self, strength: f32, ms: u64, now: u64) {
        let ms = ms.min(600);
        if ms == 0 {
            return;
        }
        motors(strength);
        self.until = Some(now + ms);
    }
}

// ---- PlayStation ------------------------------------------------------------

#[derive(Default)]
struct Sony {
    state: Option<State>,
    battery: Option<u8>,
}

const SONY: u16 = 0x054c;
const DUALSHOCK4: [u16; 3] = [0x05c4, 0x09cc, 0x0ba0];
const DUALSENSE: [u16; 2] = [0x0ce6, 0x0df2];

fn sony_thread(shared: Arc<Mutex<Sony>>) {
    let Ok(mut api) = hidapi::HidApi::new() else { return };
    loop {
        let _ = api.reset_devices();
        let _ = api.add_devices(SONY, 0);
        let found = api
            .device_list()
            .find(|d| (DUALSHOCK4.contains(&d.product_id()) || DUALSENSE.contains(&d.product_id())) && d.usage_page() == 1 && d.usage() == 5)
            .map(|d| (DUALSENSE.contains(&d.product_id()), matches!(d.bus_type(), hidapi::BusType::Bluetooth), d.open_device(&api)));
        if let Some((sense, wireless, Ok(device))) = found {
            let mut buf = [0u8; 128];
            while let Ok(n) = device.read_timeout(&mut buf, 1500) {
                if let Some((state, battery)) = sony_report(&buf[..n], sense, wireless) {
                    let mut s = shared.lock().unwrap();
                    s.state = Some(state);
                    s.battery = battery.or(s.battery);
                }
            }
            *shared.lock().unwrap() = Sony::default();
        }
        thread::sleep(Duration::from_millis(1500));
    }
}

fn sony_report(data: &[u8], sense: bool, wireless: bool) -> Option<(State, Option<u8>)> {
    // (sticks start, triggers start, buttons start, battery byte)
    let (sticks, triggers, buttons, power) = match (data.first()?, sense, wireless) {
        (0x01, true, false) => (1, 5, 8, Some(53)),
        (0x31, true, true) => (2, 6, 9, Some(54)),
        (0x01, false, false) => (1, 8, 5, Some(30)),
        (0x11, false, true) => (3, 10, 7, Some(32)),
        // Short Bluetooth report, shared by both pads.
        (0x01, _, true) => (1, 8, 5, None),
        _ => return None,
    };
    let at = |i: usize| data.get(i).copied();
    let axis = |v: u8| ((v as f32 - 127.5) / 127.5).clamp(-1.0, 1.0);
    let (b0, b1, b2) = (at(buttons)?, at(buttons + 1)?, at(buttons + 2)?);
    let mut pressed = match b0 & 15 {
        0 => UP,
        1 => UP | RIGHT,
        2 => RIGHT,
        3 => RIGHT | DOWN,
        4 => DOWN,
        5 => DOWN | LEFT,
        6 => LEFT,
        7 => LEFT | UP,
        _ => 0,
    };
    for (byte, bit, button) in [
        (b0, 0x10, X), (b0, 0x20, A), (b0, 0x40, B), (b0, 0x80, Y),
        (b1, 0x01, L1), (b1, 0x02, R1), (b1, 0x04, L2), (b1, 0x08, R2),
        (b1, 0x10, VIEW), (b1, 0x20, MENU), (b1, 0x40, L3), (b1, 0x80, R3),
        (b2, 0x01, GUIDE),
    ] {
        if byte & bit != 0 {
            pressed |= button;
        }
    }
    let state = State {
        buttons: pressed,
        left: (axis(at(sticks)?), -axis(at(sticks + 1)?)),
        right: (axis(at(sticks + 2)?), -axis(at(sticks + 3)?)),
        l2: at(triggers)? as f32 / 255.0,
        r2: at(triggers + 1)? as f32 / 255.0,
    };
    let battery = power.and_then(at).map(|b| ((b & 15) as u16 * 10 + 5).min(100) as u8);
    Some((state, battery))
}

// ---- Home button --------------------------------------------------------------

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Guide {
    /// Short press: quick menu.
    Menu,
    /// Held: straight to Home.
    Home,
}

#[derive(Default)]
struct GuideKey {
    since: Option<u64>,
    done: bool,
}

impl GuideKey {
    fn poll(&mut self, down: bool, now: u64) -> Option<Guide> {
        match (down, self.since) {
            (true, None) => {
                self.since = Some(now);
                self.done = false;
                None
            }
            (true, Some(start)) if !self.done && now - start >= 600 => {
                self.done = true;
                Some(Guide::Home)
            }
            (false, Some(_)) => {
                self.since = None;
                (!self.done).then_some(Guide::Menu)
            }
            _ => None,
        }
    }
}

// ---- button repeat --------------------------------------------------------------

/// Turns readings into presses, repeating the arrows while they are held.
#[derive(Default)]
struct Keys {
    last: u32,
    dir: u32,
    next: u64,
    count: u32,
}

impl Keys {
    /// One reading. `stick` false leaves the left stick alone: on another
    /// program's window the stick is the mouse, not the walk.
    fn poll(&mut self, s: &State, now: u64, stick: bool) -> Vec<(&'static str, bool)> {
        let mut out = vec![];
        let dir = if stick { self.direction(s) } else { self.pad_dir(s) };
        if dir != self.dir {
            self.dir = dir;
            self.next = now + 340;
            self.count = 0;
            if let Some((_, name)) = NAMES.iter().find(|(b, _)| *b == dir) {
                out.push((*name, false));
            }
        } else if dir != 0 && now >= self.next {
            self.count += 1;
            self.next = now + if self.count > 8 { 55 } else { 95 };
            if let Some((_, name)) = NAMES.iter().find(|(b, _)| *b == dir) {
                out.push((*name, true));
            }
        }
        let fresh = s.buttons & !self.last & !ARROWS;
        self.last = s.buttons;
        out.extend(NAMES.iter().filter(|(b, _)| fresh & b != 0).map(|(_, n)| (*n, false)));
        out
    }

    /// X just let go: the one button with something to hold down. Ask before `poll`.
    fn x_up(&self, s: &State) -> bool {
        self.last & X != 0 && s.buttons & X == 0
    }

    /// The direction the D-pad alone presses.
    fn pad_dir(&self, s: &State) -> u32 {
        let pad = s.buttons & ARROWS;
        if pad == 0 {
            return 0;
        }
        // On a diagonal keep going the way we were going.
        if pad & self.dir != 0 {
            self.dir
        } else {
            pad & pad.wrapping_neg()
        }
    }

    fn direction(&self, s: &State) -> u32 {
        let pad = self.pad_dir(s);
        if pad != 0 {
            return pad;
        }
        let (x, y) = s.left;
        // Letting go needs a smaller tilt than starting, so a worn stick does not flicker.
        let limit = if self.dir != 0 { 0.4 } else { 0.58 };
        if x.abs().max(y.abs()) < limit {
            0
        } else if x.abs() > y.abs() {
            if x > 0.0 { RIGHT } else { LEFT }
        } else if y > 0.0 {
            UP
        } else {
            DOWN
        }
    }

    /// Forgets what is held, so a press made elsewhere is not felt here.
    fn absorb(&mut self, s: &State) {
        self.last = s.buttons;
        self.dir = self.direction(s);
        self.next = u64::MAX;
    }
}

// ---- main loop --------------------------------------------------------------

pub fn start(app: Arc<App>) {
    let sony = Arc::new(Mutex::new(Sony::default()));
    {
        let sony = sony.clone();
        thread::spawn(move || sony_thread(sony));
    }
    thread::spawn(move || run(app, sony));
}

fn run(app: Arc<App>, sony: Arc<Mutex<Sony>>) {
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
    let winrt = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
    let mut mapped = Vec::new();
    let mut next_scan = 0;
    let mut xinput = XInput::new();
    let clock = Instant::now();
    let (mut keys, mut guide, mut pointer, mut cursor, mut web) =
        (Keys::default(), GuideKey::default(), input::Pointer::default(), input::Cursor::default(), input::Lead::default());
    let mut vibe = Vibrator::default();
    let mut info = Info::default();
    let mut next_info = 0;
    let mut next_raw = 0;
    let mut lost_at: Option<u64> = None;
    let mut route = Route::Nobody;
    let mut touched = 0;
    loop {
        let now = clock.elapsed().as_millis() as u64;
        cursor.track();
        let xbox = xinput.as_mut().and_then(XInput::poll);
        let (ps, ps_battery) = {
            let s = sony.lock().unwrap();
            (s.state, s.battery)
        };
        let native = match (xbox, ps) {
            (Some(a), Some(b)) => Some(if busy(&b) { b } else { a }),
            (a, b) => a.or(b),
        };
        // Cache enumeration, and give the original backend priority when a device
        // is exposed through both Windows Gaming Input and XInput or Sony HID.
        if winrt && now >= next_scan {
            next_scan = now + 1000;
            mapped.clear();
            if let Ok(pads) = windows::Gaming::Input::Gamepad::Gamepads() {
                mapped.extend(pads.into_iter());
            }
        }
        let mut state = native;
        if !native.as_ref().is_some_and(busy) {
            for pad in &mapped {
                if let Ok(reading) = pad.GetCurrentReading() {
                    let s = mapped_state(reading);
                    if busy(&s) { state = Some(s); break; }
                    if state.is_none() { state = Some(s); }
                }
            }
        }
        vibe.step(xbox.is_some(), now);

        if state.is_some() != info.connected || now >= next_info {
            next_info = now + 5000;
            let fresh = Info {
                connected: state.is_some(),
                kind: if ps.is_some() { "playstation" } else { "xbox" },
                battery: if ps.is_some() { ps_battery } else { xinput.as_ref().filter(|_| xbox.is_some()).and_then(|x| x.battery()) },
            };
            if fresh != info {
                if fresh.connected && !info.connected {
                    // A pad can drop out for a moment while switching mode.
                    if lost_at.take().is_none() {
                        app.pad_connected();
                    }
                } else if !fresh.connected && info.connected {
                    lost_at = Some(now);
                    app.diary("controller perso");
                }
                info = fresh;
                *app.pad.lock().unwrap() = info.clone();
                app.emit("pad-info", &info);
            }
        }
        // Long enough for a wireless pad to come back from a lost signal: hiding
        // too soon left the player looking at whatever was behind Vela.
        if lost_at.is_some_and(|t| now - t > 9000) {
            lost_at = None;
            app.pad_lost();
        }

        let Some(state) = state else {
            pointer.release();
            thread::sleep(Duration::from_millis(120));
            continue;
        };

        if let Some(action) = guide.poll(state.buttons & GUIDE != 0, now) {
            app.guide(action, "pad");
        }

        // Home has its own reasons to leave Vela.
        if state.buttons & !GUIDE != 0 {
            touched = now;
        } else if state.buttons != 0 {
            touched = 0;
        }
        let target = app.route();
        if target != route {
            app.diary(&format!("pad: {route:?} -> {target:?}, tasti {:#x}, {}", state.buttons, input::held()));
            // A launcher of the desktop that comes up by itself while the pad is
            // in use: nobody asked for it, so the front goes back to Vela.
            if route == Route::Vela && now - touched < 700 && app.take_back() {
                app.diary("ripreso il davanti");
                keys.absorb(&state);
                continue;
            }
            if route == Route::Pointer {
                // The frame belongs to the window being walked: it has no
                // place to stay once the pad goes elsewhere.
                focus::aside();
            }
            pointer.release();
            keys.absorb(&state);
            pointer.absorb(&state);
            route = target;
            // On a new window the stick leads until the D-pad is used.
            web = input::Lead::default();
            if matches!(route, Route::Pointer | Route::Web) {
                cursor.restore();
            }
        }
        match route {
            Route::Vela | Route::Keyboard => {
                let page = if route == Route::Vela { "main" } else { "keyboard" };
                if keys.x_up(&state) {
                    app.emit_to(page, "pad-up", &"x");
                }
                let pressed = keys.poll(&state, now, true);
                if !pressed.is_empty() {
                    cursor.press(now);
                }
                for (name, repeat) in pressed {
                    app.emit_to(page, "pad", &(name, repeat));
                }
            }
            Route::Tv => {
                let pressed = keys.poll(&state, now, true);
                if !pressed.is_empty() {
                    cursor.press(now);
                }
                for (name, _) in pressed {
                    input::tv_key(name);
                }
            }
            Route::Web => {
                // A web page is walked with the keys and pointed at with the
                // stick: the hand that moved last decides what A does.
                if pointer.tick(&state, web.step(&state), now) {
                    app.open_keyboard();
                }
            }
            Route::Pointer => {
                // The stick stays the mouse; the D-pad walks the window's
                // controls, on a thread of its own. The hand that moved last
                // decides what A and X do: click, or act on that control.
                let clicks = web.step(&state);
                pointer.drive(&state, clicks, now);
                pointer.right(&state, clicks);
                for (name, _) in keys.poll(&state, now, false) {
                    if !for_mouse(name, clicks) {
                        focus::press(name);
                    }
                }
            }
            Route::Nobody => {}
        }
        if matches!(route, Route::Vela | Route::Keyboard | Route::Tv) {
            cursor.hide(now, apps::foreground());
        }
        // The controller test reads the whole pad: the raw state goes to it
        // about 60 times a second, only while the test is open and Vela is
        // the one in front.
        if route == Route::Vela && now >= next_raw && app.pad_stream.load(Ordering::Relaxed) {
            next_raw = now + 16;
            app.emit_to("main", "pad-state", &state);
        }
        app.pad_seen.store(now, Ordering::Relaxed);
        thread::sleep(Duration::from_millis(if route == Route::Nobody { 16 } else { 8 }));
    }
}

/// The mouse already used this button: the focused control must not hear it too.
fn for_mouse(name: &str, clicks: bool) -> bool {
    clicks && matches!(name, "a" | "x")
}

/// Who is listening to the controller right now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Route {
    Vela,
    Keyboard,
    /// A TV page that understands arrow keys.
    Tv,
    /// A web app: the stick moves the mouse, the pad face walks the page.
    Web,
    /// A normal Windows app: the pad moves the mouse.
    Pointer,
    /// A game, which reads the pad by itself.
    Nobody,
}

/// What is in front, reduced to the facts routing needs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Front {
    Vela,
    Keyboard,
    FileDialog,
    MediaTv,
    Media,
    Game,
    Desktop,
    Browser,
    Other,
}

/// The player's choice wins only after Vela's own windows. Closed to the
/// background, Vela must never send input of any kind.
pub fn route(front: Front, fullscreen: bool, launching: bool, assist: bool, override_: Option<bool>, background: bool) -> Route {
    if background {
        return Route::Nobody;
    }
    match front {
        Front::Vela => return Route::Vela,
        Front::Keyboard => return Route::Keyboard,
        Front::FileDialog => return Route::Pointer,
        _ => {}
    }
    if let Some(on) = override_ {
        // Off also means silence for a web app, so a cloud game in it can read the pad alone.
        return if on && front == Front::Media {
            Route::Web
        } else if on {
            Route::Pointer
        } else if front == Front::MediaTv {
            Route::Tv
        } else {
            Route::Nobody
        };
    }
    match front {
        Front::MediaTv => Route::Tv,
        Front::Media => Route::Web,
        Front::Game => Route::Nobody,
        _ if fullscreen && !matches!(front, Front::Desktop | Front::Browser) => Route::Nobody,
        // While a game starts, its launcher may ask something.
        _ if launching || assist => Route::Pointer,
        _ => Route::Nobody,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vibration_follows_the_level() {
        assert_eq!(felt(0.4, 0.0), 0.0);
        assert_eq!(felt(0.4, 0.5), 0.4);
        assert_eq!(felt(0.4, 1.0), 0.8);
        assert_eq!(felt(0.9, 1.0), 1.0);
        // The lightest level can still be felt.
        assert!(felt(0.18, 0.05) >= 0.08);
    }

    #[test]
    fn guide_short_and_long() {
        let mut g = GuideKey::default();
        assert_eq!(g.poll(true, 0), None);
        assert_eq!(g.poll(false, 200), Some(Guide::Menu));
        assert_eq!(g.poll(true, 1000), None);
        assert_eq!(g.poll(true, 1600), Some(Guide::Home));
        assert_eq!(g.poll(true, 2600), None);
        assert_eq!(g.poll(false, 2700), None);
        assert_eq!(g.poll(false, 2800), None);
    }

    #[test]
    fn a_clicks_until_the_d_pad_is_used_and_again_when_the_stick_moves() {
        let mut lead = input::Lead::default();
        let at = |buttons: u32, x: f32| State { buttons, left: (x, 0.0), ..Default::default() };
        assert!(lead.step(&at(A, 0.0)));
        assert!(for_mouse("a", true) && for_mouse("x", true) && !for_mouse("b", true));
        assert!(!lead.step(&at(RIGHT, 0.0)));
        assert!(!lead.step(&at(A, 0.0)) && !for_mouse("a", false));
        assert!(lead.step(&at(0, 0.8)));
        assert!(lead.step(&at(A, 0.0)));
    }

    #[test]
    fn arrows_repeat_and_buttons_do_not() {
        let mut k = Keys::default();
        let s = State { buttons: RIGHT | A, ..Default::default() };
        assert_eq!(k.poll(&s, 0, true), vec![("right", false), ("a", false)]);
        assert_eq!(k.poll(&s, 100, true), vec![]);
        assert_eq!(k.poll(&s, 350, true), vec![("right", true)]);
        assert_eq!(k.poll(&State::default(), 400, true), vec![]);
        assert_eq!(k.poll(&s, 420, true).len(), 2);
    }

    #[test]
    fn on_another_window_the_stick_is_only_the_mouse() {
        let mut k = Keys::default();
        let stick = State { left: (1.0, 0.0), ..Default::default() };
        assert_eq!(k.poll(&stick, 0, false), vec![]);
        k.poll(&State::default(), 10, false);
        // Back on Vela's own screens the stick walks, as it always has.
        assert_eq!(k.poll(&stick, 20, true), vec![("right", false)]);
    }

    #[test]
    fn ticks_wait_seventy_ms_and_get_lighter_when_fast() {
        let mut ticks = Ticks::default();
        assert_eq!(ticks.at(0, 0.2), Some(0.2));
        assert_eq!(ticks.at(30, 0.2), None);
        assert_eq!(ticks.at(69, 0.2), None);
        let fast = ticks.at(70, 0.2).unwrap();
        assert!(fast < 0.2);
        assert_eq!(ticks.at(120, 0.2), None);
        // A slow move after the rush is back to full strength.
        assert_eq!(ticks.at(210, 0.2), Some(0.2));
    }

    #[test]
    fn holding_a_direction_never_ticks_faster_than_the_gap() {
        let mut ticks = Ticks::default();
        let mut felt = vec![];
        for now in (0..600u64).step_by(55) {
            if ticks.at(now, 0.2).is_some() {
                felt.push(now);
            }
        }
        assert!(felt.len() >= 5);
        assert!(felt.windows(2).all(|pair| pair[1] - pair[0] >= TICK_GAP));
    }

    #[test]
    fn letting_go_of_x_is_told_once() {
        let mut k = Keys::default();
        let held = State { buttons: X, ..Default::default() };
        assert!(!k.x_up(&held));
        k.poll(&held, 0, true);
        assert!(!k.x_up(&held));
        assert!(k.x_up(&State::default()));
        k.poll(&State::default(), 10, true);
        assert!(!k.x_up(&State::default()));
    }

    #[test]
    fn held_buttons_do_not_leak_between_screens() {
        let mut k = Keys::default();
        let s = State { buttons: A | DOWN, ..Default::default() };
        k.absorb(&s);
        assert_eq!(k.poll(&s, 5000, true), vec![]);
        k.poll(&State::default(), 5100, true);
        assert_eq!(k.poll(&s, 5200, true).len(), 2);
    }

    #[test]
    fn the_test_screen_sees_every_button_stick_and_trigger() {
        let value = serde_json::to_value(State {
            buttons: A | L2 | GUIDE,
            left: (0.25, -0.5),
            right: (-1.0, 1.0),
            l2: 0.5,
            r2: 1.0,
        })
        .unwrap();
        assert_eq!(value["buttons"], (A | L2 | GUIDE) as u64);
        assert_eq!(value["left"], serde_json::json!([0.25, -0.5]));
        assert_eq!(value["right"], serde_json::json!([-1.0, 1.0]));
        assert_eq!(value["l2"], 0.5);
        assert_eq!(value["r2"], 1.0);
    }

    #[test]
    fn reads_playstation_reports() {
        // DualSense over USB: sticks centred, cross pressed, pad down, Home pressed.
        let mut usb = [0u8; 64];
        usb[0] = 1;
        usb[1..5].copy_from_slice(&[128, 128, 128, 0]);
        usb[8] = 0x24;
        usb[10] = 1;
        usb[53] = 0x07;
        let (s, battery) = sony_report(&usb, true, false).unwrap();
        assert_eq!(s.buttons, A | DOWN | GUIDE);
        assert!(s.right.1 > 0.9 && s.left.0.abs() < 0.01);
        assert_eq!(battery, Some(75));
        // DualShock 4 over USB: triangle and no direction.
        let mut ds4 = [0u8; 64];
        ds4[0] = 1;
        ds4[1..5].copy_from_slice(&[255, 128, 128, 128]);
        ds4[5] = 0x88;
        let (s, _) = sony_report(&ds4, false, false).unwrap();
        assert_eq!(s.buttons, Y);
        assert!(s.left.0 > 0.99);
        // Cut reports are ignored.
        assert!(sony_report(&[1, 2], true, false).is_none());
        assert!(sony_report(&[], false, true).is_none());
    }

    #[test]
    fn routes_by_what_is_in_front() {
        assert_eq!(route(Front::Other, true, true, false, None, false), Route::Nobody);
        assert_eq!(route(Front::Other, false, true, false, None, false), Route::Pointer);
        assert_eq!(route(Front::Vela, true, true, false, None, false), Route::Vela);
        assert_eq!(route(Front::Keyboard, false, true, false, Some(true), false), Route::Keyboard);
        assert_eq!(route(Front::FileDialog, true, true, false, Some(false), false), Route::Pointer);
        assert_eq!(route(Front::Browser, true, false, true, None, false), Route::Pointer);
        assert_eq!(route(Front::Other, true, false, true, None, false), Route::Nobody);
        assert_eq!(route(Front::Desktop, true, false, false, None, false), Route::Nobody);
        assert_eq!(route(Front::Other, false, false, false, None, false), Route::Nobody);
    }

    #[test]
    fn override_is_automatic_for_tv_and_nothing_else() {
        assert_eq!(route(Front::MediaTv, true, true, true, Some(false), false), Route::Tv);
        assert_eq!(route(Front::MediaTv, true, true, true, Some(true), false), Route::Pointer);
        assert_eq!(route(Front::Other, true, true, true, Some(false), false), Route::Nobody);
        assert_eq!(route(Front::Other, true, true, true, Some(true), false), Route::Pointer);
        assert_eq!(route(Front::Media, false, false, false, Some(false), false), Route::Nobody);
    }

    #[test]
    fn web_apps_take_the_stick_and_the_face() {
        // On a web page the stick stays the mouse and the face walks with arrow keys.
        assert_eq!(route(Front::Media, true, true, true, None, false), Route::Web);
        assert_eq!(route(Front::Media, true, true, true, Some(true), false), Route::Web);
        // The switch off is silence, so a cloud game in a web app reads the pad alone.
        assert_eq!(route(Front::Media, true, true, true, Some(false), false), Route::Nobody);
    }

    #[test]
    fn background_never_sends_input() {
        for front in [Front::Vela, Front::Keyboard, Front::FileDialog, Front::MediaTv, Front::Media, Front::Game, Front::Desktop, Front::Browser, Front::Other] {
            assert_eq!(route(front, false, true, true, Some(true), true), Route::Nobody);
        }
    }
}
