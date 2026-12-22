//! Sends mouse and keyboard input, so ordinary Windows apps can be used from
//! the couch. Only active for apps opened from Vela, never inside a game.

use crate::{apps, pad::{self, State}};
use windows::Win32::{
    Foundation::POINT,
    Graphics::Gdi::{GetDC, GetDeviceCaps, GetMonitorInfoW, ReleaseDC, LOGPIXELSX, MONITORINFO},
    UI::{
        Input::KeyboardAndMouse::*,
        WindowsAndMessaging::{GetCursorInfo, GetCursorPos, GetSystemMetrics, SetCursorPos, CURSOR_SHOWING, CURSORINFO, SM_CXSCREEN, SM_CYSCREEN},
    },
};

/// Pages and apps sometimes paint their own cursor. Park Windows' cursor after
/// a pad button, and wait for a real mouse move before doing it again.
#[derive(Default)]
pub struct Cursor {
    last: Option<(i32, i32)>,
    parked: bool,
    /// Where the cursor was before it was parked.
    from: (i32, i32),
    due: Option<u64>,
}

impl Cursor {
    pub fn press(&mut self, now: u64) {
        if !self.parked {
            self.due.get_or_insert(now + 150);
        }
    }

    /// Our own parked move must not count as the player using the mouse.
    pub fn track(&mut self) {
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_ok() {
            let point = (p.x, p.y);
            if self.last.is_some_and(|last| last != point) {
                self.parked = false;
                self.due = None;
            }
            self.last = Some(point);
        }
    }

    /// The pad is about to drive the cursor: bring it back where it can be seen.
    pub fn restore(&mut self) {
        self.due = None;
        if std::mem::take(&mut self.parked) && unsafe { SetCursorPos(self.from.0, self.from.1) }.is_ok() {
            self.last = Some(self.from);
        }
    }

    pub fn hide(&mut self, now: u64, front: isize) {
        if self.due.is_none_or(|due| now < due) || front == 0 {
            return;
        }
        self.due = None;
        let mut info = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        if unsafe { GetCursorInfo(&mut info) }.is_err() || info.flags.0 & CURSOR_SHOWING.0 == 0 || info.hCursor.0.is_null() {
            return;
        }
        unsafe {
            let mut monitor = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if !GetMonitorInfoW(apps::monitor(front), &mut monitor).as_bool() {
                return;
            }
            // The middle of the right edge: corners and the bottom edge wake
            // docks and corner actions, which then come in front of Vela.
            let aside = (monitor.rcMonitor.right - 1, (monitor.rcMonitor.top + monitor.rcMonitor.bottom) / 2);
            if SetCursorPos(aside.0, aside.1).is_ok() {
                self.parked = true;
                self.from = self.last.unwrap_or(aside);
                self.last = Some(aside);
            }
        }
    }
}

/// Where the pointer is, for the diary. Only a build made on purpose to hunt a
/// problem also looks at the keyboard: a published Vela never does.
pub fn held() -> String {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    #[cfg(feature = "diary-keys")]
    let keys = {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        let held: Vec<String> = (0x01..0xFFu16).filter(|vk| unsafe { GetAsyncKeyState(*vk as i32) } < 0).map(|vk| format!("{vk:#x}")).collect();
        format!("tastiera [{}], ", held.join(" "))
    };
    #[cfg(not(feature = "diary-keys"))]
    let keys = "";
    format!("{keys}puntatore {},{}", p.x, p.y)
}

fn send(list: &[INPUT]) {
    unsafe { SendInput(list, std::mem::size_of::<INPUT>() as i32) };
}

fn key(vk: u16, up: bool) -> INPUT {
    let extended = matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B | 0x5D);
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

fn unicode(unit: u16, up: bool) -> INPUT {
    let flags = if up { KEYEVENTF_UNICODE | KEYEVENTF_KEYUP } else { KEYEVENTF_UNICODE };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: i32) -> INPUT {
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

pub fn tap(vk: u16) {
    send(&[key(vk, false), key(vk, true)]);
}

/// Tab backwards: the keyboard's other way round.
pub fn shift_tab() {
    send(&[key(0x10, false), key(0x09, false), key(0x09, true), key(0x10, true)]);
}

/// Alt + Left: back in browsers and folders.
pub fn back() {
    send(&[key(0x12, false), key(0x25, false), key(0x25, true), key(0x12, true)]);
}

/// The menu key of whatever has the focus.
pub fn context() {
    tap(0x5D);
}

/// Releases a key nobody is holding. It only tells Windows the player is here.
pub fn nudge() {
    send(&[key(0x87, true)]); // F24
}

pub fn type_text(text: &str) {
    let list: Vec<INPUT> = text.encode_utf16().flat_map(|u| [unicode(u, false), unicode(u, true)]).collect();
    if !list.is_empty() {
        send(&list);
    }
}

/// The keys of the on-screen keyboard that are not letters.
fn named(name: &str) -> Option<u16> {
    Some(match name {
        "backspace" => 0x08,
        "tab" => 0x09,
        "enter" => 0x0D,
        "escape" => 0x1B,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "end" => 0x23,
        "home" => 0x24,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "print" => 0x2C,
        "insert" => 0x2D,
        "delete" => 0x2E,
        "win" => 0x5B,
        "context" => 0x5D,
        _ => {
            let n: u16 = name.strip_prefix('f')?.parse().ok()?;
            (1..=12).contains(&n).then_some(0x6F + n)?
        }
    })
}

/// One key with Ctrl, Alt, Shift or Windows held: `name` is a named key or a
/// single character, found where the player's own keyboard has it.
pub fn stroke(name: &str, mods: &[String]) {
    let mut held: Vec<u16> = [("ctrl", 0x11), ("alt", 0x12), ("shift", 0x10), ("win", 0x5B)]
        .into_iter()
        .filter(|(m, _)| mods.iter().any(|x| x == m))
        .map(|(_, vk)| vk)
        .collect();
    let vk = match named(name) {
        Some(vk) => vk,
        None => {
            let mut units = name.encode_utf16();
            let (Some(unit), None) = (units.next(), units.next()) else { return };
            let found = unsafe { VkKeyScanW(unit) };
            // This keyboard has no such key: a combination would mean nothing.
            if found == -1 {
                return;
            }
            if found & 0x100 != 0 && !held.contains(&0x10) {
                held.push(0x10);
            }
            (found & 0xFF) as u16
        }
    };
    let mut list: Vec<INPUT> = held.iter().map(|m| key(*m, false)).collect();
    list.extend([key(vk, false), key(vk, true)]);
    list.extend(held.iter().rev().map(|m| key(*m, true)));
    send(&list);
}

/// Keys for TV-style pages such as YouTube on TV.
pub fn tv_key(button: &str) {
    let vk = match button {
        "up" => 0x26,
        "down" => 0x28,
        "left" => 0x25,
        "right" => 0x27,
        "a" => 0x0D,
        "b" => 0x1B,
        "x" | "menu" => 0xB3, // play or pause
        _ => return,
    };
    tap(vk);
}

/// On a web page and in a Windows app the pad has two hands: the D-pad walks
/// from control to control, the stick moves the mouse. The hand that acted last decides what A
/// does, so only fresh actions count, not whatever is still being held.
#[derive(Default)]
pub struct Lead {
    face: bool,
    was_face: bool,
    was_moving: bool,
}

impl Lead {
    /// One reading; true when A should click, as it does everywhere else.
    pub fn step(&mut self, s: &State) -> bool {
        let face = s.buttons & pad::ARROWS != 0;
        // The dead zone keeps a worn stick from counting as a move.
        let moving = deadzone(s.left.0, s.left.1) != (0.0, 0.0);
        if face && !self.was_face {
            self.face = true;
        }
        // A stick that starts moving is the newer hand, even while the face is held.
        if moving && !self.was_moving {
            self.face = false;
        }
        self.was_face = face;
        self.was_moving = moving;
        !self.face
    }
}

/// Turns the sticks into a mouse.
#[derive(Default)]
pub struct Pointer {
    motion: Motion,
    last: u32,
    /// Buttons held since before the pad started driving the mouse.
    ignore: u32,
    left_down: bool,
    right_down: bool,
}

/// Dead zone of the stick's distance from the centre.
const DEAD: f32 = 0.18;
/// Lean on one axis below this is dropped, so a straight push does not drift.
const AXIS_DEAD: f32 = 0.07;
/// Tilt where speed starts rising faster than a straight line.
const CURVE: f32 = 2.2;
/// Full-tilt pointer speed at 1080p, in pixels per second.
const MAX_SPEED: f32 = 1600.0;
/// Reference desktop for pointer speed: 1920x1080 at 96 DPI.
const REF_W: f32 = 1920.0;
const REF_H: f32 = 1080.0;
/// A stick pushed past 90% of its travel goes a little faster after a hold.
const FAST_TILT: f32 = 0.9;
const RAMP_AFTER: u64 = 250;
const RAMP_MS: f32 = 800.0;
const RAMP_GAIN: f32 = 0.6;
/// Holding LT slows the pointer for fine aiming.
const FINE_TRIGGER: f32 = 0.3;
const FINE: f32 = 1.0 / 3.0;
/// Below NEAR the stick has come home; below STILL a tilt is only noise.
const NEAR: f32 = 0.3;
const STILL: f32 = 0.35;
/// A click made just after letting go keeps the pointer still for this long.
const SETTLE_MS: u64 = 80;
/// Right stick wheel speed at full tilt, in wheel units per second.
const SCROLL_SPEED: f32 = 1800.0;
/// Smallest wheel chunk sent, so a slow scroll does not flood the app.
const SCROLL_STEP: f32 = 12.0;
/// Longest step used after a pause, so the pointer never jumps.
const MAX_STEP_MS: u64 = 64;

/// Radial dead zone with a smooth start, so leaving the centre never jumps.
/// Each axis has its own tiny dead zone too, to stop drift on a worn stick.
fn deadzone(x: f32, y: f32) -> (f32, f32) {
    let x = if x.abs() < AXIS_DEAD { 0.0 } else { x };
    let y = if y.abs() < AXIS_DEAD { 0.0 } else { y };
    let r = (x * x + y * y).sqrt();
    let t = ((r - DEAD) / (1.0 - DEAD)).clamp(0.0, 1.0);
    if r == 0.0 || t == 0.0 {
        return (0.0, 0.0);
    }
    let k = t / r;
    (x * k, y * k)
}

/// Speed factor for a tilt from 0 to 1: very slow near the centre, quick at the edge.
fn curve(tilt: f32) -> f32 {
    tilt.clamp(0.0, 1.0).powf(CURVE)
}

/// Extra speed after holding the stick at its edge, gentle so aim stays steady.
fn ramp(held_ms: u64) -> f32 {
    if held_ms <= RAMP_AFTER {
        return 1.0;
    }
    let u = ((held_ms - RAMP_AFTER) as f32 / RAMP_MS).clamp(0.0, 1.0);
    1.0 + RAMP_GAIN * u
}

/// Pointer speed follows the physical desktop: full tilt crosses 1080p and 4K
/// in the same time. `w` and `h` are the logical desktop size and `dpi` its scaling.
fn screen_scale(w: f32, h: f32, dpi: f32) -> f32 {
    let k = (dpi / 96.0).max(0.5);
    let (w, h) = (w * k, h * k);
    ((w * w + h * h).sqrt() / (REF_W * REF_W + REF_H * REF_H).sqrt()).clamp(0.5, 4.0)
}

/// Speed scale of the main display: physical pixels relative to 1080p.
fn desktop_scale() -> f32 {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1) as f32;
        let h = GetSystemMetrics(SM_CYSCREEN).max(1) as f32;
        let dc = GetDC(None);
        let dpi = if dc.0.is_null() { 96.0 } else { GetDeviceCaps(dc, LOGPIXELSX).clamp(96, 480) as f32 };
        if !dc.0.is_null() {
            ReleaseDC(None, dc);
        }
        // A DPI-aware window already gets physical pixels from the metrics.
        screen_scale(w * 96.0 / dpi, h * 96.0 / dpi, dpi)
    }
}

/// Seconds since the last step, capped so a long pause does not make the pointer jump.
fn seconds(last: Option<u64>, now: u64) -> f32 {
    last.map_or(0.0, |t| now.saturating_sub(t).min(MAX_STEP_MS) as f32 / 1000.0)
}

/// Whole pixels for this step; the leftover fraction waits for the next step,
/// so a slow stick still moves a pixel at a time.
fn advance(rest: &mut (f32, f32), vx: f32, vy: f32, dt: f32) -> (i32, i32) {
    rest.0 += vx * dt;
    rest.1 += vy * dt;
    let (dx, dy) = (rest.0.trunc(), rest.1.trunc());
    rest.0 -= dx;
    rest.1 -= dy;
    (dx as i32, dy as i32)
}

/// Wheel units for this step, sent only in chunks big enough for ordinary apps.
fn wheel_step(rest: &mut f32, rate: f32, dt: f32) -> Option<i32> {
    *rest += rate * dt;
    if rest.abs() < SCROLL_STEP {
        return None;
    }
    let step = rest.trunc();
    *rest -= step;
    (step != 0.0).then_some(step as i32)
}

/// Arithmetic of the sticks, without Windows calls, so it can be tested.
#[derive(Default)]
struct Motion {
    /// Leftover pointer pixels from the last step.
    rest: (f32, f32),
    /// Leftover wheel units from the last step.
    wheel: f32,
    at: Option<u64>,
    /// Whether the stick was pushed past the still zone.
    away: bool,
    /// When the stick came home, for the quiet click window.
    settled: Option<u64>,
    /// When the stick reached its edge, for the gentle speed-up.
    edge: Option<u64>,
    /// Speed scale of the main display: 1.0 at 1080p, zero until first used.
    scale: f32,
}

impl Motion {
    /// One reading: whole pointer pixels and wheel units to send, if any.
    fn step(&mut self, s: &State, clicking: bool, now: u64) -> ((i32, i32), Option<i32>) {
        if self.scale == 0.0 {
            self.scale = desktop_scale();
        }
        let dt = seconds(self.at, now);
        self.at = Some(now);

        let raw = (s.left.0 * s.left.0 + s.left.1 * s.left.1).sqrt();
        // Hysteresis: a real push has to pass STILL, and coming home starts the
        // quiet window only once the stick is back inside NEAR.
        if raw > STILL {
            self.away = true;
        } else if raw <= NEAR && self.away {
            self.away = false;
            self.settled = Some(now);
        }
        let settled = self.settled.is_some_and(|t| now.saturating_sub(t) < SETTLE_MS);
        if !settled {
            self.settled = None;
        }
        if raw > FAST_TILT {
            self.edge.get_or_insert(now);
        } else {
            self.edge = None;
        }

        let (tx, ty) = deadzone(s.left.0, s.left.1);
        let tilt = (tx * tx + ty * ty).sqrt();
        // Around a click, tiny noise must not nudge the pointer; a real push drags.
        let hold = (clicking || settled) && raw < STILL;
        let held = self.edge.map_or(0, |t| now.saturating_sub(t));
        let speed = if hold {
            0.0
        } else {
            let fine = if s.l2 > FINE_TRIGGER { FINE } else { 1.0 };
            curve(tilt) * ramp(held) * fine * self.scale * MAX_SPEED
        };
        let (vx, vy) = if tilt > 0.0 { (tx / tilt * speed, -ty / tilt * speed) } else { (0.0, 0.0) };
        let pixels = advance(&mut self.rest, vx, vy, dt);

        let (rx, ry) = deadzone(s.right.0, s.right.1);
        let rtilt = (rx * rx + ry * ry).sqrt();
        let scroll = if rtilt > 0.0 { curve(rtilt) * ry / rtilt * SCROLL_SPEED } else { 0.0 };
        let wheel = wheel_step(&mut self.wheel, scroll, dt);
        (pixels, wheel)
    }
}

impl Pointer {
    /// One step of the hands every screen keeps: the left stick as the mouse,
    /// the right stick as the wheel, the triggers as clicks. Returns the
    /// buttons newly pressed.
    pub fn drive(&mut self, s: &State, a_clicks: bool, now: u64) -> u32 {
        self.ignore &= s.buttons;
        let buttons = s.buttons & !self.ignore;
        let clicking = buttons & (pad::A | pad::R2) != 0;
        let ((dx, dy), wheel) = self.motion.step(s, clicking, now);
        if dx != 0 || dy != 0 {
            send(&[mouse(MOUSEEVENTF_MOVE, dx, dy, 0)]);
        }
        if let Some(step) = wheel {
            send(&[mouse(MOUSEEVENTF_WHEEL, 0, 0, step)]);
        }
        let a = if a_clicks { pad::A } else { 0 };
        let left = buttons & (a | pad::R2) != 0;
        if left != self.left_down {
            self.left_down = left;
            send(&[mouse(if left { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP }, 0, 0, 0)]);
        }
        let fresh = buttons & !self.last;
        self.last = buttons;
        fresh
    }

    /// X as the right mouse button, while the stick is the hand in use.
    pub fn right(&mut self, s: &State, x_clicks: bool) {
        let right = x_clicks && s.buttons & !self.ignore & pad::X != 0;
        if right != self.right_down {
            self.right_down = right;
            send(&[mouse(if right { MOUSEEVENTF_RIGHTDOWN } else { MOUSEEVENTF_RIGHTUP }, 0, 0, 0)]);
        }
    }

    /// One step of a web page, about every 8 ms, where the face walks with
    /// arrow keys beside the mouse hands. Returns true when the keyboard is
    /// requested. `a_clicks` is false after the face was used: A presses Enter.
    pub fn tick(&mut self, s: &State, a_clicks: bool, now: u64) -> bool {
        let fresh = self.drive(s, a_clicks, now);
        self.right(s, true);
        for (button, vk) in [(pad::UP, 0x26), (pad::DOWN, 0x28), (pad::LEFT, 0x25), (pad::RIGHT, 0x27), (pad::MENU, 0x0D), (pad::B, 0x1B), (pad::R1, 0x09)] {
            if fresh & button != 0 {
                tap(vk);
            }
        }
        if fresh & pad::A != 0 && !a_clicks {
            tap(0x0D);
        }
        if fresh & pad::L1 != 0 {
            back();
        }
        fresh & pad::Y != 0
    }

    /// Never leave a mouse button stuck when the pad goes somewhere else.
    pub fn release(&mut self) {
        if self.left_down {
            send(&[mouse(MOUSEEVENTF_LEFTUP, 0, 0, 0)]);
        }
        if self.right_down {
            send(&[mouse(MOUSEEVENTF_RIGHTUP, 0, 0, 0)]);
        }
        *self = Self::default();
    }

    pub fn absorb(&mut self, s: &State) {
        self.ignore = s.buttons;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn motion() -> Motion {
        Motion { scale: 1.0, ..Default::default() }
    }

    fn left(x: f32, y: f32) -> State {
        State { left: (x, y), ..Default::default() }
    }

    /// Total pointer pixels over one second, stepping the clock every `step_ms`.
    fn travel(step_ms: u64, stick: State, trigger: f32) -> i32 {
        let mut m = Motion { at: Some(0), ..motion() };
        let s = State { l2: trigger, ..stick };
        let mut total = 0;
        let mut now = 0;
        while now < 1000 {
            now += step_ms;
            total += m.step(&s, false, now).0 .0;
        }
        total
    }

    #[test]
    fn the_keyboard_knows_its_keys_by_name() {
        assert_eq!(named("f1"), Some(0x70));
        assert_eq!(named("f12"), Some(0x7B));
        assert_eq!(named("delete"), Some(0x2E));
        for wrong in ["f0", "f13", "f", "a", "", "forward"] {
            assert_eq!(named(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn dead_zone_is_round_smooth_and_has_no_drift() {
        assert_eq!(deadzone(0.0, 0.0), (0.0, 0.0));
        assert_eq!(deadzone(DEAD * 0.9, 0.0), (0.0, 0.0));
        // Just past the edge movement starts from zero, with no jump.
        let (x, y) = deadzone(DEAD + 0.001, 0.0);
        assert!(x > 0.0 && x < 0.01 && y == 0.0);
        let c = DEAD / 2.0f32.sqrt();
        assert_eq!(deadzone(c - 0.0001, c - 0.0001), (0.0, 0.0));
        let (bx, by) = deadzone(c + 0.0001, c + 0.0001);
        assert!((bx * bx + by * by).sqrt() < 0.01);
        // Full tilt reaches full speed, even on a diagonal, and keeps direction.
        let full = deadzone(1.0, 0.0);
        assert!((full.0 - 1.0).abs() < 1e-4 && full.1 == 0.0);
        let diag = deadzone(1.0, 1.0);
        assert!((diag.0 * diag.0 + diag.1 * diag.1).sqrt() <= 1.0 + 1e-4);
        assert!((diag.0 - diag.1).abs() < 1e-4);
        // A slight sideways lean on a straight push is dropped, not drift.
        let straight = deadzone(0.02, 0.9);
        assert_eq!(straight.0, 0.0);
        assert!(straight.1 > 0.8);
    }

    #[test]
    fn curve_is_slow_at_the_centre_and_quick_at_the_edge() {
        assert_eq!(curve(0.0), 0.0);
        assert_eq!(curve(1.0), 1.0);
        assert!(curve(0.5) > 0.15 && curve(0.5) < 0.25);
        let low = curve(0.2) - curve(0.1);
        let high = curve(1.0) - curve(0.9);
        assert!(high > low * 5.0);
        // A tiny tilt moves well under one pixel a frame; full tilt is quick.
        assert!(MAX_SPEED * curve(0.05) / 60.0 < 1.0);
        assert!(MAX_SPEED * curve(1.0) / 60.0 > 20.0);
    }

    #[test]
    fn holding_full_tilt_speeds_up_gently() {
        assert_eq!(ramp(0), 1.0);
        assert_eq!(ramp(RAMP_AFTER), 1.0);
        let just = ramp(RAMP_AFTER + 1);
        assert!(just > 1.0 && just < 1.01);
        assert!(ramp(RAMP_AFTER + 400) > ramp(RAMP_AFTER + 100));
        let top = ramp(RAMP_AFTER + 5000);
        assert!(top > 1.5 && top < 1.7);
    }

    #[test]
    fn steps_use_elapsed_time_and_never_jump_after_a_pause() {
        assert_eq!(seconds(None, 500), 0.0);
        assert!((seconds(Some(100), 108) - 0.008).abs() < 1e-6);
        assert_eq!(seconds(Some(100), 100_000), MAX_STEP_MS as f32 / 1000.0);
        assert_eq!(seconds(Some(200), 100), 0.0);
    }

    #[test]
    fn slow_moves_add_up_their_leftover_pixels() {
        let mut rest = (0.0, 0.0);
        let mut total = 0;
        for _ in 0..250 {
            total += advance(&mut rest, 50.0, -25.0, 0.008).0;
        }
        // 50 px/s for two seconds is 100 px, though each step is only 0.4 px.
        assert!((total - 100).abs() <= 1, "total {total}");
        assert!(rest.0.abs() < 1.0 && rest.1.abs() < 1.0);
        let mut rest = (0.0, 0.0);
        let mut moved = 0;
        for _ in 0..125 {
            moved += advance(&mut rest, 2.0, 0.0, 0.008).0;
        }
        // 2 px/s is 0.016 px a step: it still moves a pixel or two in a second.
        assert!((1..=2).contains(&moved), "moved {moved}");
    }

    #[test]
    fn movement_is_the_same_at_any_frame_rate() {
        let stick = left(0.6, 0.0);
        let slow = travel(8, stick, 0.0);
        let medium = travel(20, stick, 0.0);
        let uneven = travel(25, stick, 0.0);
        assert!(slow > 80, "moved {slow}");
        assert!((slow - medium).abs() <= 2, "{slow} vs {medium}");
        assert!((slow - uneven).abs() <= 2, "{slow} vs {uneven}");
    }

    #[test]
    fn left_trigger_slows_the_pointer_to_a_third() {
        let stick = left(0.6, 0.0);
        let normal = travel(8, stick, 0.0) as f32;
        let fine = travel(8, stick, 0.8) as f32;
        assert!((fine / normal - 1.0 / 3.0).abs() < 0.05, "{fine} / {normal}");
    }

    #[test]
    fn click_stability_ignores_tiny_tilts_but_drags_on_a_real_push() {
        let mut m = motion();
        let tiny = left(0.3, 0.0);
        // With A held, a tiny tilt never moves the pointer, however long it lasts.
        let mut moved = 0;
        for i in 0..30u64 {
            moved += m.step(&tiny, true, 100 + i * 8).0 .0;
        }
        assert_eq!(moved, 0);
        // Pushing properly while holding A still drags.
        let drag = left(0.8, 0.0);
        let mut moved = 0;
        for i in 0..10u64 {
            moved += m.step(&drag, true, 400 + i * 8).0 .0;
        }
        assert!(moved > 0, "drag moved {moved}");
    }

    #[test]
    fn tiny_noise_is_ignored_for_80_ms_after_the_stick_comes_home() {
        let mut m = motion();
        let far = left(0.8, 0.0);
        let home = left(0.0, 0.0);
        let noise = left(0.32, 0.0);
        m.step(&far, false, 0);
        m.step(&far, false, 8);
        // The stick comes back near the centre at 16 ms.
        m.step(&home, false, 16);
        let mut moved = 0;
        for t in (24..=88u64).step_by(8) {
            moved += m.step(&noise, false, t).0 .0;
        }
        assert_eq!(moved, 0);
        // Once the 80 ms window is over, the same small tilt moves again.
        let mut moved = 0;
        for t in (96..=400u64).step_by(8) {
            moved += m.step(&noise, false, t).0 .0;
        }
        assert!(moved > 0, "moved {moved}");
    }

    #[test]
    fn full_tilt_ramps_up_after_a_short_hold_and_resets() {
        let mut m = Motion { at: Some(0), ..motion() };
        let full = left(1.0, 0.0);
        let home = left(0.0, 0.0);
        let mut early = 0;
        for t in (8..=240u64).step_by(8) {
            early += m.step(&full, false, t).0 .0;
        }
        let mut late = 0;
        for t in (1000..=1232u64).step_by(8) {
            late += m.step(&full, false, t).0 .0;
        }
        assert!(late > early, "late {late} vs early {early}");
        // Letting the stick rest forgets the ramp.
        m.step(&home, false, 1300);
        let mut again = 0;
        for t in (1308..=1540u64).step_by(8) {
            again += m.step(&full, false, t).0 .0;
        }
        assert!((early - again).abs() <= 2, "early {early} vs again {again}");
    }

    #[test]
    fn scroll_uses_time_leftovers_and_a_curve() {
        let mut rest = 0.0;
        let mut sent = 0;
        for _ in 0..125 {
            if let Some(step) = wheel_step(&mut rest, 1000.0, 0.008) {
                sent += step;
            }
        }
        assert!((sent - 1000).abs() <= 12, "sent {sent}");
        let mut m = Motion { at: Some(0), ..motion() };
        let mut slow = 0;
        for t in (8..=1000u64).step_by(8) {
            slow += m.step(&State { right: (0.0, 0.35), ..Default::default() }, false, t).1.unwrap_or(0);
        }
        let mut m = Motion { at: Some(0), ..motion() };
        let mut fast = 0;
        for t in (8..=1000u64).step_by(8) {
            fast += m.step(&State { right: (0.0, 1.0), ..Default::default() }, false, t).1.unwrap_or(0);
        }
        assert!(fast > slow * 4, "fast {fast}, slow {slow}");
    }

    #[test]
    fn speed_scales_with_the_screen_and_its_dpi() {
        assert!((screen_scale(1920.0, 1080.0, 96.0) - 1.0).abs() < 0.01);
        assert!((screen_scale(3840.0, 2160.0, 96.0) - 2.0).abs() < 0.01);
        // The same 4K screen at 200% shows Windows a 1920x1080 logical desktop.
        assert!((screen_scale(1920.0, 1080.0, 192.0) - 2.0).abs() < 0.01);
        // A 1080p laptop at 150% shows 1280x720 and still feels like 1080p.
        assert!((screen_scale(1280.0, 720.0, 144.0) - 1.0).abs() < 0.05);
    }

    #[test]
    fn a_follows_the_hand_that_moved_last() {
        let mut lead = Lead::default();
        let stick = State { left: (0.9, 0.0), ..Default::default() };
        // Before anything, A clicks, as it always has.
        assert!(lead.step(&State::default()));
        // The face just pressed: A presses Enter, and keeps doing so.
        assert!(!lead.step(&State { buttons: pad::RIGHT, ..Default::default() }));
        assert!(!lead.step(&State::default()));
        // A stick that just moved: A clicks again.
        assert!(lead.step(&stick));
        // A stick still held is an old hand: a face just pressed means Enter.
        let both = State { buttons: pad::RIGHT, left: (0.9, 0.0), ..Default::default() };
        assert!(!lead.step(&both));
        assert!(!lead.step(&both));
        // Nothing new happens: the choice stays.
        assert!(!lead.step(&State::default()));
        // The stick, back from a rest, is the newer hand again.
        assert!(lead.step(&stick));
        // A worn stick resting inside the dead zone changes nothing.
        let mut worn = Lead { face: true, ..Default::default() };
        assert!(!worn.step(&State { left: (0.1, 0.0), ..Default::default() }));
    }
}
