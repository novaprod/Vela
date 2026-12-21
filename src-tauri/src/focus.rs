//! Walking another program's window with the D-pad, the way Tab walks a
//! computer, but in the pressed direction. Windows tells where every button
//! is (UI Automation); the nearest one that way takes the keyboard focus, and
//! a small frame shows where it landed. Where Windows says nothing about the
//! window, the pad falls back to Tab, Shift+Tab and the plain arrows.

use crate::{apps, input, App};
use std::{
    sync::{mpsc, Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::{GUID, IUnknown, VARIANT, w},
    Win32::{
        Foundation::{COLORREF, HWND, HINSTANCE, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::Gdi::{
            BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection, DeleteObject, GetMonitorInfoW, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER,
            BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC, HBITMAP, HGDIOBJ, MONITORINFO,
        },
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            Accessibility::{
                AutomationElementMode_Full, IUIAutomation, IUIAutomationCacheRequest, IUIAutomationElement, IUIAutomationInvokePattern,
                IUIAutomationRangeValuePattern, IUIAutomationSelectionItemPattern, IUIAutomationSelectionPattern, IUIAutomationTogglePattern,
                OrientationType_Horizontal, OrientationType_Vertical, TreeScope_Descendants, UIA_DocumentControlTypeId, UIA_GroupControlTypeId,
                UIA_PositionInSetPropertyId, UIA_RangeValuePatternId, UIA_SelectionPatternId, UIA_SizeOfSetPropertyId,
                UIA_TabControlTypeId, UIA_TabItemControlTypeId, UIA_WindowControlTypeId,
                UIA_BoundingRectanglePropertyId, UIA_ButtonControlTypeId, UIA_CheckBoxControlTypeId, UIA_ComboBoxControlTypeId,
                UIA_ControlTypePropertyId, UIA_EditControlTypeId, UIA_InvokePatternId, UIA_IsEnabledPropertyId,
                UIA_IsKeyboardFocusablePropertyId, UIA_IsOffscreenPropertyId, UIA_ListControlTypeId, UIA_ListItemControlTypeId,
                UIA_MenuBarControlTypeId, UIA_MenuControlTypeId, UIA_MenuItemControlTypeId, UIA_ProcessIdPropertyId,
                UIA_RadioButtonControlTypeId, UIA_SelectionItemPatternId, UIA_SliderControlTypeId, UIA_SpinnerControlTypeId,
                UIA_CustomControlTypeId, UIA_PaneControlTypeId, UIA_ThumbControlTypeId, UIA_ToolBarControlTypeId, UIA_TogglePatternId, UIA_TreeControlTypeId, UIA_TreeItemControlTypeId,
            },
            WindowsAndMessaging::*,
        },
    },
};

/// How long the frame stays after the last press of the D-pad.
const SHOW: Duration = Duration::from_millis(2000);
/// While the frame shows, how often it follows the control and the clock.
const FOLLOW: Duration = Duration::from_millis(150);
/// After an action, when to look at where the focus really went.
const SETTLE: Duration = Duration::from_millis(250);
/// How long a window may take to say where its controls are before Tab steps
/// in. Tab ignores the direction, so only for a window that is really stuck.
const SLOW: Duration = Duration::from_millis(700);
/// The dark ring around the control, the white line inside it, and the gap.
const RING: i32 = 4;
const LINE: i32 = 3;
const GAP: i32 = 3;
/// Pixel colours, pre-multiplied the way UpdateLayeredWindow wants them.
const CLEAR: u32 = 0x0000_0000;
/// Near-black at three quarters opacity: the shadow of the frame.
const SHADE: u32 = 0xBE0C_0C0C;
const LIGHT: u32 = 0xFFFF_FFFF;

/// The control types the rules speak of, by their Windows numbers.
const BUTTON: i32 = UIA_ButtonControlTypeId.0;
const CHECKBOX: i32 = UIA_CheckBoxControlTypeId.0;
const COMBO: i32 = UIA_ComboBoxControlTypeId.0;
const CUSTOM: i32 = UIA_CustomControlTypeId.0;
const DOCUMENT: i32 = UIA_DocumentControlTypeId.0;
const EDIT: i32 = UIA_EditControlTypeId.0;
const GROUP: i32 = UIA_GroupControlTypeId.0;
const ITEM: i32 = UIA_ListItemControlTypeId.0;
const LIST: i32 = UIA_ListControlTypeId.0;
const MENUBAR: i32 = UIA_MenuBarControlTypeId.0;
const MENU: i32 = UIA_MenuControlTypeId.0;
const MENUITEM: i32 = UIA_MenuItemControlTypeId.0;
const PANE: i32 = UIA_PaneControlTypeId.0;
const RADIO: i32 = UIA_RadioButtonControlTypeId.0;
const SLIDER: i32 = UIA_SliderControlTypeId.0;
const SPINNER: i32 = UIA_SpinnerControlTypeId.0;
const TAB: i32 = UIA_TabControlTypeId.0;
const TABITEM: i32 = UIA_TabItemControlTypeId.0;
const THUMB: i32 = UIA_ThumbControlTypeId.0;
const TOOLBAR: i32 = UIA_ToolBarControlTypeId.0;
const TREE: i32 = UIA_TreeControlTypeId.0;
const TREEITEM: i32 = UIA_TreeItemControlTypeId.0;
const WINDOW: i32 = UIA_WindowControlTypeId.0;

// ---- choosing, in words a test can read --------------------------------------

/// A rectangle on the screen: left, top, right, bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    fn of(raw: RECT) -> Self {
        Self { l: raw.left, t: raw.top, r: raw.right, b: raw.bottom }
    }
    /// True when the other one lies inside it.
    fn holds(&self, r: &Rect) -> bool {
        self.l <= r.l && self.t <= r.t && self.r >= r.r && self.b >= r.b
    }
    fn empty(&self) -> bool {
        self.r <= self.l || self.b <= self.t
    }
    /// True when some part of it shows on this screen.
    fn shows(&self, screen: &Rect) -> bool {
        self.l < screen.r && screen.l < self.r && self.t < screen.b && screen.t < self.b
    }
}

/// Which way the D-pad points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// The control to jump to, the way a TV screen chooses: it must really lie
/// beyond the edge of the current one, and what stands in line with it comes
/// first. Distances go from edge to edge: from the centre, a wide row looked
/// far from its own neighbours. None when nothing lies that way.
pub fn nearest(rects: &[Rect], from: Rect, dir: Dir) -> Option<usize> {
    let here = Span::of(from, dir);
    let mut best: Option<(f32, usize)> = None;
    for (i, r) in rects.iter().enumerate() {
        if *r == from || r.empty() {
            continue;
        }
        let there = Span::of(*r, dir);
        let ahead = there.middle() - here.middle();
        let gap = there.start - here.end;
        // Neighbours may overlap a little. A button inside a row, or the row
        // around a button, counts only when it clearly sits to that side.
        let beyond = gap >= -0.5 * there.long().min(here.long());
        let nested = (r.holds(&from) || from.holds(r)) && ahead > 0.25 * there.long().max(here.long());
        let astray = (there.low - here.high).max(here.low - there.high).max(0.0);
        // A row scrolled half under a toolbar covers the buttons it leads to:
        // they are still that way, only never before anything clearly beyond.
        let covered = astray == 0.0 && there.start > here.start && there.end > here.end;
        if ahead <= 0.0 || !(beyond || nested || covered) {
            continue;
        }
        let drift = ((there.low + there.high) - (here.low + here.high)).abs() / 2.0;
        let score = gap.max(0.0) + 3.0 * astray + 0.2 * drift + if beyond || nested { 0.0 } else { 10_000.0 };
        if best.is_none_or(|(low, _)| score < low) {
            best = Some((score, i));
        }
    }
    best.map(|(_, i)| i)
}

/// A rectangle seen along a direction: where it starts and ends that way, and
/// what it covers across.
struct Span {
    start: f32,
    end: f32,
    low: f32,
    high: f32,
}

impl Span {
    fn of(r: Rect, dir: Dir) -> Self {
        let (l, t, r, b) = (r.l as f32, r.t as f32, r.r as f32, r.b as f32);
        match dir {
            Dir::Right => Self { start: l, end: r, low: t, high: b },
            Dir::Left => Self { start: -r, end: -l, low: t, high: b },
            Dir::Down => Self { start: t, end: b, low: l, high: r },
            Dir::Up => Self { start: -b, end: -t, low: l, high: r },
        }
    }
    fn middle(&self) -> f32 {
        (self.start + self.end) / 2.0
    }
    fn long(&self) -> f32 {
        self.end - self.start
    }
}

/// Programs also call "focusable" the invisible boxes around their buttons.
/// Walking onto one shows nothing and loses the way: only what they hold stays.
fn wrapper(all: &[(Rect, i32)], i: usize) -> bool {
    let (rect, kind) = all[i];
    kind == THUMB
        || matches!(kind, GROUP | TOOLBAR | PANE | CUSTOM)
            && all.iter().enumerate().any(|(j, (r, k))| {
                j != i && rect.holds(r) && (*r != rect || !matches!(*k, GROUP | TOOLBAR | PANE | CUSTOM) || j < i)
            })
}

// Chromium can give the whole page the focus. Walk its children instead.
fn target(kind: i32) -> bool {
    !matches!(kind, DOCUMENT | WINDOW)
}

fn origin(kind: Option<i32>, rect: Rect, (x, y): (i32, i32)) -> Rect {
    if kind.is_some_and(target) && !rect.empty() {
        rect
    } else {
        Rect { l: x, r: x, t: y, b: y }
    }
}

// A contenteditable box can be a Group when it has keyboard focus.
fn text_field(focused: i32) -> bool {
    matches!(focused, EDIT | GROUP)
}

fn forward(dir: Dir) -> bool {
    matches!(dir, Dir::Right | Dir::Down)
}

fn at_end(value: f64, min: f64, max: f64, increasing: bool) -> bool {
    if increasing { value >= max } else { value <= min }
}

#[derive(Clone, Copy, PartialEq)]
enum Arrows {
    Walk,
    Inside,
    Edge,
}

fn arrows(kind: i32, dir: Dir, vertical: bool, edge: bool) -> Arrows {
    let across = matches!(dir, Dir::Left | Dir::Right);
    let along = match kind {
        COMBO => true,
        MENU | MENUITEM => !across,
        MENUBAR => across,
        LIST | ITEM | SLIDER | SPINNER | TAB | TABITEM => across != vertical,
        _ => return Arrows::Walk,
    };
    if along {
        if edge { Arrows::Edge } else { Arrows::Inside }
    } else if matches!(kind, MENU | MENUITEM | MENUBAR) {
        Arrows::Inside
    } else {
        Arrows::Walk
    }
}

/// What the D-pad does next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Walk to this one of the window's controls.
    Pick(usize),
    /// Leave the arrow to the element with the focus.
    Arrow,
    /// The window said nothing about its controls: what a keyboard does.
    Tab,
    /// The edge of the window: nowhere to go.
    Stay,
}

/// Give the caret an arrow only after looking for a way out.
fn plan(rects: &[Rect], from: Rect, control: Option<i32>, dir: Dir, arrows: Arrows) -> Step {
    if rects.is_empty() {
        return Step::Tab;
    }
    if arrows == Arrows::Inside {
        return Step::Arrow;
    }
    if let Some(i) = nearest(rects, from, dir) {
        return Step::Pick(i);
    }
    if arrows == Arrows::Edge {
        return Step::Tab;
    }
    if control.is_some_and(|kind| text_field(kind) || matches!(kind, TREE | TREEITEM)) {
        return Step::Arrow;
    }
    Step::Stay
}

// Check only the chosen control: a page can replace it after the scan.
fn choose(rects: &[Rect], from: Rect, kind: Option<i32>, dir: Dir, arrows: Arrows, live: impl Fn(usize) -> bool) -> Step {
    let mut candidates = rects.to_vec();
    // Leaving the last row must not put focus back on its list.
    if arrows == Arrows::Edge {
        for r in &mut candidates {
            if r.holds(&from) {
                *r = Rect::default();
            }
        }
    }
    let mut step = plan(&candidates, from, kind, dir, arrows);
    while let Step::Pick(i) = step {
        if live(i) {
            return step;
        }
        candidates[i] = Rect::default();
        step = nearest(&candidates, from, dir).map_or(Step::Tab, Step::Pick);
    }
    step
}

/// The arrow key of a direction.
fn vk(dir: Dir) -> u16 {
    match dir {
        Dir::Up => 0x26,
        Dir::Down => 0x28,
        Dir::Left => 0x25,
        Dir::Right => 0x27,
    }
}

// ---- what the pad asks for ---------------------------------------------------

/// One thing the pad loop wants. Kept on one thread of our own: Windows can
/// take its time telling where a window's controls are, and the pad loop,
/// which moves the pointer, must never wait for that.
enum Ask {
    Walk(Dir),
    Face(&'static str),
    /// The pad went somewhere else: the frame has no place on screen.
    Aside,
}

static ASKS: Mutex<Vec<Ask>> = Mutex::new(Vec::new());
static KNOCK: Condvar = Condvar::new();

/// One button of the pad, from the loop that reads it.
pub fn press(name: &'static str) {
    let ask = match name {
        "up" => Ask::Walk(Dir::Up),
        "down" => Ask::Walk(Dir::Down),
        "left" => Ask::Walk(Dir::Left),
        "right" => Ask::Walk(Dir::Right),
        "a" | "b" | "x" | "y" | "menu" | "r1" | "l1" => Ask::Face(name),
        _ => return,
    };
    let mut asks = ASKS.lock().unwrap();
    asks.push(ask);
    KNOCK.notify_all();
}

/// The pad left the other windows behind: take the frame away.
pub fn aside() {
    let mut asks = ASKS.lock().unwrap();
    asks.push(Ask::Aside);
    KNOCK.notify_all();
}

/// A held direction repeats faster than a window can be walked: only the
/// newest of a run of moves survives. Everything else keeps its order.
fn squeezed(asks: Vec<Ask>) -> Vec<Ask> {
    let mut out: Vec<Ask> = vec![];
    for ask in asks {
        if matches!(ask, Ask::Walk(_)) && matches!(out.last(), Some(Ask::Walk(_))) {
            out.pop();
        }
        out.push(ask);
    }
    out
}

/// Waits for the pad's next ask, or until `by`, when something is due.
fn wait(by: Option<Instant>) -> Vec<Ask> {
    let mut slot = ASKS.lock().unwrap();
    loop {
        if !slot.is_empty() {
            return std::mem::take(&mut *slot);
        }
        let Some(by) = by else {
            slot = KNOCK.wait(slot).unwrap();
            continue;
        };
        if Instant::now() >= by {
            return vec![];
        }
        let (back, left) = KNOCK.wait_timeout(slot, by - Instant::now()).unwrap();
        slot = back;
        if left.timed_out() && slot.is_empty() {
            return vec![];
        }
    }
}

// ---- the frame ----------------------------------------------------------------

/// The little window that rings the focused control. Every pixel of it is
/// painted here and handed to Windows in one piece, so it never flickers.
#[derive(Default)]
struct Frame {
    hwnd: HWND,
    /// The window is on screen.
    shown: bool,
    /// The control being ringed, kept to follow it as it moves.
    mark: Option<IUIAutomationElement>,
    rect: Rect,
    /// When the two seconds without the D-pad end.
    until: Option<Instant>,
    /// Where the mouse was when the ring went up.
    mouse: (i32, i32),
    dc: HDC,
    /// The DC's own little bitmap, so the sheet can be let go of.
    plain: HGDIOBJ,
    sheet: HBITMAP,
    pixels: *mut u32,
    size: (i32, i32),
}

impl Frame {
    /// Rings a control and starts the two seconds over.
    fn show(&mut self, mark: IUIAutomationElement, rect: Rect) {
        self.mark = Some(mark);
        self.until = Some(Instant::now() + SHOW);
        self.mouse = mouse();
        self.shown = true;
        self.draw(rect);
        // On top of everything, without waking anything up.
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
        }
    }

    fn hide(&mut self) {
        if !self.shown {
            return;
        }
        self.shown = false;
        self.until = None;
        self.mark = None;
        self.rect = Rect::default();
        unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
    }

    /// Paints the ring around `rect` and puts the window on it, all in one
    /// call: a white line inside a dark one, readable on any background, and
    /// nothing in the middle, so the control stays plain to see.
    fn draw(&mut self, rect: Rect) {
        self.rect = rect;
        let out = RING + LINE + GAP;
        let rect = Rect { l: rect.l - out, t: rect.t - out, r: rect.r + out, b: rect.b + out };
        let (w, h) = ((rect.r - rect.l).max(1), (rect.b - rect.t).max(1));
        unsafe {
            self.build();
            if self.size != (w, h) {
                self.reshape(w, h);
            }
            let mut i = 0;
            for y in 0..h {
                for x in 0..w {
                    let edge = x.min(w - 1 - x).min(y).min(h - 1 - y);
                    *self.pixels.add(i) = if edge < RING { SHADE } else if edge < RING + LINE { LIGHT } else { CLEAR };
                    i += 1;
                }
            }
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let ok = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT { x: rect.l, y: rect.t }),
                Some(&SIZE { cx: w, cy: h }),
                self.dc,
                Some(&POINT { x: 0, y: 0 }),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            if ok.is_err() {
                self.hide();
            }
        }
    }

    /// The frame's rounds while it shows: go when the mouse moves or the two
    /// seconds end, and trail the control if it moves under the ring.
    fn follow(&mut self) {
        if !self.shown {
            return;
        }
        if self.until.is_none_or(|at| Instant::now() < at) && mouse() == self.mouse {
            let Some(mark) = self.mark.clone() else { return self.hide() };
            match unsafe { mark.CurrentBoundingRectangle() } {
                Ok(raw) => {
                    let rect = Rect::of(raw);
                    if rect.empty() {
                        self.hide();
                    } else if rect != self.rect {
                        self.draw(rect);
                    }
                }
                // The control is gone: so is the ring.
                Err(_) => self.hide(),
            }
        } else {
            self.hide();
        }
    }

    /// Brings the window to life the first time it is asked for.
    unsafe fn build(&mut self) {
        if !self.hwnd.is_invalid() {
            return;
        }
        let instance = GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default();
        let class = WNDCLASSW { lpfnWndProc: Some(pass), hInstance: instance, lpszClassName: w!("VelaFocus"), ..Default::default() };
        let _ = RegisterClassW(&class);
        // On top of everything, never in the taskbar, never taking the focus
        // and never in the way of a click: only a picture on the glass.
        self.hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("VelaFocus"),
            None,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            instance,
            None,
        )
        .unwrap_or_default();
        self.dc = CreateCompatibleDC(None);
    }

    /// Reshapes the pixel sheet. A bitmap still chosen by its DC cannot be
    /// freed, so the DC gets its own little one back first.
    unsafe fn reshape(&mut self, w: i32, h: i32) {
        if !self.plain.is_invalid() {
            let _ = SelectObject(self.dc, self.plain);
            let _ = DeleteObject(self.sheet);
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // rows start at the top
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        self.sheet = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
        if self.sheet.is_invalid() || bits.is_null() {
            return self.hide();
        }
        let chosen = SelectObject(self.dc, self.sheet);
        if self.plain.is_invalid() && !chosen.is_invalid() {
            self.plain = chosen;
        }
        self.pixels = bits as *mut u32;
        self.size = (w, h);
    }
}

/// The frame window needs Windows' own answer to everything.
unsafe extern "system" fn pass(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    DefWindowProcW(hwnd, msg, wp, lp)
}

/// Where the mouse is, for the moment the player's hand goes back to it.
fn mouse() -> (i32, i32) {
    let mut p = POINT::default();
    (unsafe { GetCursorPos(&mut p) }.is_ok()).then_some((p.x, p.y)).unwrap_or((0, 0))
}

/// Drops the frame window's few messages: nothing there is for us.
fn drain() {
    let mut msg = MSG::default();
    while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {}
}

// ---- the walk itself -----------------------------------------------------------

/// A slow first scan can still serve the next press.
#[derive(Default)]
struct Targets {
    rects: Vec<Rect>,
    walk: Vec<IUIAutomationElement>,
}

impl Targets {
    unsafe fn step(&self, cache: &IUIAutomationCacheRequest, focus: Option<&Focus>, last: Option<Rect>, dir: Dir, arrows: Arrows) -> Step {
        let kind = focus.map(|f| f.kind);
        let from = match last {
            Some(rect) if focus.is_none() => rect,
            _ => origin(kind, focus.map(|f| f.rect).unwrap_or_default(), mouse()),
        };
        choose(&self.rects, from, kind, dir, arrows, |i| {
            let live = self.walk[i].BuildUpdatedCache(cache).ok().and_then(|e| target_rect(&e));
            live == Some(self.rects[i])
        })
    }
}

unsafe fn target_rect(e: &IUIAutomationElement) -> Option<Rect> {
    let rect = Rect::of(e.CachedBoundingRectangle().ok()?);
    (target(e.CachedControlType().ok()?.0) && !rect.empty() && e.CachedIsKeyboardFocusable().ok()?.as_bool()
        && e.CachedIsEnabled().ok()?.as_bool() && !e.CachedIsOffscreen().ok()?.as_bool()).then_some(rect)
}

unsafe fn look(uia: &IUIAutomation, cache: &IUIAutomationCacheRequest, front: isize) -> Option<Targets> {
    let window = uia.ElementFromHandleBuildCache(HWND(front as *mut _), cache).ok()?;
    let mut sight = Targets::default();
    // The controls that can take the keyboard focus, on screen and alive.
    let yes = VARIANT::from(true);
    let condition = uia.CreatePropertyCondition(UIA_IsKeyboardFocusablePropertyId, &yes).ok()?;
    let screen = screen_of(front);
    if let Ok(found) = window.FindAllBuildCache(TreeScope_Descendants, &condition, cache) {
        let (mut all, mut elements) = (vec![], vec![]);
        for i in 0..found.Length().unwrap_or(0) {
            let Ok(e) = found.GetElement(i) else { continue };
            let Some(rect) = target_rect(&e).filter(|r| r.shows(&screen)) else { continue };
            let Ok(kind) = e.CachedControlType() else { continue };
            all.push((rect, kind.0));
            elements.push(e);
        }
        for (i, e) in elements.into_iter().enumerate() {
            if !wrapper(&all, i) {
                sight.rects.push(all[i].0);
                sight.walk.push(e);
            }
        }
    }
    Some(sight)
}

struct Focus {
    element: IUIAutomationElement,
    rect: Rect,
    kind: i32,
}

unsafe fn focused(uia: &IUIAutomation, cache: &IUIAutomationCacheRequest, front: isize) -> Option<Focus> {
    let f = uia.GetFocusedElementBuildCache(cache).ok()?;
    let kind = f.CachedControlType().ok()?.0;
    let rect = Rect::of(f.CachedBoundingRectangle().ok()?);
    (f.CachedProcessId().ok()? as u32 == apps::owner(front) && target(kind) && !rect.empty()
        && !f.CachedIsOffscreen().ok()?.as_bool() && f.CachedIsEnabled().ok()?.as_bool())
        .then_some(Focus { element: f, rect, kind })
}

// Some lists keep focus on the list and expose the current row as a selection.
unsafe fn item_edge(uia: &IUIAutomation, item: &IUIAutomationElement, dir: Dir) -> Option<bool> {
    let number = |id| i32::try_from(&item.GetCurrentPropertyValue(id).ok()?).ok();
    if let (Some(pos), Some(size)) = (number(UIA_PositionInSetPropertyId), number(UIA_SizeOfSetPropertyId)) {
        if pos > 0 && size >= pos {
            return Some(at_end(pos.into(), 1.0, size.into(), forward(dir)));
        }
    }
    let walker = uia.ControlViewWalker().ok()?;
    let kind = item.CurrentControlType().ok()?;
    let mut row = item.clone();
    // A broken provider can return the same sibling forever.
    for _ in 0..32 {
        let next = if forward(dir) { walker.GetNextSiblingElement(&row) } else { walker.GetPreviousSiblingElement(&row) };
        let Ok(next) = next else { return Some(true) };
        if next.CurrentControlType().ok()? == kind && next.CurrentIsEnabled().ok()?.as_bool() {
            return Some(false);
        }
        row = next;
    }
    None
}

unsafe fn navigation(uia: &IUIAutomation, current: &Focus, dir: Dir) -> Arrows {
    let focus = &current.element;
    let mut kind = current.kind;
    let mut vertical = matches!(kind, ITEM | LIST);
    let edge = match kind {
        SLIDER | SPINNER => {
            vertical = focus.CurrentOrientation().ok() == Some(OrientationType_Vertical);
            focus.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId).ok().and_then(|range| {
                Some(at_end(range.CurrentValue().ok()?, range.CurrentMinimum().ok()?, range.CurrentMaximum().ok()?,
                    matches!(dir, Dir::Right | Dir::Up)))
            })
        }
        LIST | COMBO | TAB | MENU | MENUBAR => {
            vertical = match kind {
                LIST => focus.CurrentOrientation().ok() != Some(OrientationType_Horizontal),
                TAB => focus.CurrentOrientation().ok() == Some(OrientationType_Vertical),
                _ => false,
            };
            focus.GetCurrentPatternAs::<IUIAutomationSelectionPattern>(UIA_SelectionPatternId)
                .and_then(|p| p.GetCurrentSelection()).and_then(|s| s.GetElement(0)).ok()
                .and_then(|row| item_edge(uia, &row, dir))
        }
        ITEM | MENUITEM | TABITEM => {
            let parent = uia.ControlViewWalker().and_then(|w| w.GetParentElement(focus)).ok();
            if let Some(parent) = parent {
                if kind == MENUITEM && parent.CurrentControlType().is_ok_and(|t| t.0 == MENUBAR) {
                    kind = MENUBAR;
                }
                if kind == ITEM {
                    vertical = parent.CurrentOrientation().ok() != Some(OrientationType_Horizontal);
                } else if kind == TABITEM {
                    vertical = parent.CurrentOrientation().ok() == Some(OrientationType_Vertical);
                }
            }
            item_edge(uia, focus, dir)
        }
        _ => None,
    };
    arrows(kind, dir, vertical, edge.unwrap_or(false))
}

/// The part of the screen the window in front is on.
fn screen_of(front: isize) -> Rect {
    unsafe {
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(apps::monitor(front), &mut info).as_bool() {
            return Rect::default();
        }
        Rect::of(info.rcMonitor)
    }
}

/// The one object that knows where every window's controls are. Always there
/// since Windows 7; asked for by its class id.
fn ui_automation() -> Option<IUIAutomation> {
    const CLASS: GUID = GUID::from_values(0xff48dba4, 0x60ef, 0x4201, [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e]);
    unsafe { CoCreateInstance::<Option<&IUnknown>, IUIAutomation>(&CLASS, None, CLSCTX_INPROC_SERVER).ok() }
}

/// Everything a walk reads, asked for in one go: one trip into the other
/// program, not one per control.
fn cache_of(uia: &IUIAutomation) -> Option<IUIAutomationCacheRequest> {
    unsafe {
        let cache = uia.CreateCacheRequest().ok()?;
        for property in [UIA_BoundingRectanglePropertyId, UIA_ControlTypePropertyId, UIA_IsEnabledPropertyId, UIA_IsKeyboardFocusablePropertyId, UIA_IsOffscreenPropertyId, UIA_ProcessIdPropertyId] {
            cache.AddProperty(property).ok()?;
        }
        // Full elements, so they can be asked again later: where they moved,
        // and the focus they were given.
        cache.SetAutomationElementMode(AutomationElementMode_Full).ok()?;
        Some(cache)
    }
}

// ---- the walker ----------------------------------------------------------------

fn tab(dir: Dir) {
    if forward(dir) {
        input::tap(0x09);
    } else {
        input::shift_tab();
    }
}

// Chromium may still be building its tree. Only a reader that meets the
// timer on the zero-capacity channel may act on the result.
type Deadline = (isize, Dir, mpsc::Receiver<()>);

fn timer(app: Arc<App>) -> mpsc::Sender<Deadline> {
    let (send, requests) = mpsc::channel::<Deadline>();
    thread::spawn(move || {
        for (front, dir, ready) in requests {
            if ready.recv_timeout(SLOW) == Err(mpsc::RecvTimeoutError::Timeout)
                && app.route() == crate::pad::Route::Pointer && apps::foreground() == front {
                tab(dir);
            }
        }
    });
    send
}

/// The one thread that walks other programs' windows.
struct Walker {
    app: Arc<App>,
    /// None when this Windows cannot be asked where anything is.
    uia: Option<IUIAutomation>,
    cache: Option<IUIAutomationCacheRequest>,
    timer: mpsc::Sender<Deadline>,
    late: Option<(isize, Instant, Targets)>,
    /// The last control reached, in which window, and where the mouse was.
    last: Option<(isize, Rect, (i32, i32))>,
    frame: Frame,
    /// A look at where the focus really went, still due.
    settle: Option<Instant>,
}

/// Starts the walker. It sleeps until the pad walks a window.
pub fn start(app: Arc<App>) {
    thread::spawn(move || {
        // UI Automation wants COM, in the apartment it is happiest with.
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); };
        run(app);
    });
}

fn run(app: Arc<App>) {
    let uia = ui_automation();
    let cache = uia.as_ref().and_then(cache_of);
    let mut walker = Walker { timer: timer(app.clone()), app, uia, cache, late: None, last: None, frame: Frame::default(), settle: None };
    loop {
        let by = [walker.frame.shown.then(|| Instant::now() + FOLLOW), walker.settle].into_iter().flatten().min();
        for ask in squeezed(wait(by)) {
            match ask {
                Ask::Aside => {
                    walker.late = None;
                    walker.settle = None;
                    walker.frame.hide();
                }
                Ask::Walk(dir) => walker.walk(dir),
                Ask::Face(name) => walker.face(name),
            }
        }
        if walker.frame.shown || walker.settle.is_some() {
            walker.tick();
        }
    }
}

impl Walker {
    /// The frame's rounds, and after an action the look at where the focus
    /// really went.
    fn tick(&mut self) {
        self.frame.follow();
        drain();
        if self.settle.is_some_and(|at| Instant::now() >= at) {
            self.settle = None;
            self.look_again();
        }
    }

    /// The window to walk, if it is one Vela may touch. Never Vela itself,
    /// the secure desktop or a window raised above Vela's reach: those are
    /// left alone, in silence.
    fn front(&self) -> Option<isize> {
        let front = apps::foreground();
        if front == 0 || self.app.ours(front) {
            return None;
        }
        // A window whose own process cannot even be named is not ours to touch.
        apps::process_path(apps::owner(front)).is_some().then_some(front)
    }

    /// One press of the D-pad in another program's window.
    fn walk(&mut self, dir: Dir) {
        let Some(front) = self.front() else { return };
        let (Some(uia), Some(cache)) = (&self.uia, &self.cache) else { return self.plain(dir) };
        let (ready, wait) = mpsc::sync_channel(0);
        let _ = self.timer.send((front, dir, wait));
        let sight = match self.late.take() {
            Some((window, at, sight)) if window == front && at.elapsed() < SHOW => sight,
            _ => unsafe { look(uia, cache, front) }.unwrap_or_default(),
        };
        // Even after a slow scan, read the focus afresh: Tab may have moved it.
        let focus = unsafe { focused(uia, cache, front) };
        // Some pages take the focus and do not say so: go on from there.
        let last = self.last.filter(|(window, _, at)| *window == front && *at == mouse()).map(|(_, rect, _)| rect);
        let step = unsafe {
            let arrows = focus.as_ref().map_or(Arrows::Walk, |f| navigation(uia, f, dir));
            sight.step(cache, focus.as_ref(), last, dir, arrows)
        };
        if ready.send(()).is_err() {
            if !sight.rects.is_empty() {
                self.late = Some((front, Instant::now(), sight));
            }
            self.frame.hide();
            self.settle = Some(Instant::now() + SETTLE);
            return;
        }
        if apps::foreground() != front || self.app.route() != crate::pad::Route::Pointer {
            return;
        }
        match step {
            Step::Pick(i) => {
                let walk = &sight.walk[i];
                if unsafe { walk.SetFocus() }.is_err() {
                    if apps::foreground() == front && self.app.route() == crate::pad::Route::Pointer {
                        self.plain(dir);
                    }
                    return;
                }
                self.last = Some((front, sight.rects[i], mouse()));
                self.frame.show(walk.clone(), sight.rects[i]);
                self.settle = Some(Instant::now() + SETTLE);
            }
            Step::Arrow => {
                input::tap(vk(dir));
                if let Some(focus) = focus {
                    self.frame.show(focus.element, focus.rect);
                }
                self.settle = Some(Instant::now() + SETTLE);
            }
            Step::Tab => self.plain(dir),
            Step::Stay => {}
        }
    }

    /// What a keyboard always does, for the windows Windows says nothing
    /// about: Tab forward, Shift+Tab back.
    fn plain(&mut self, dir: Dir) {
        tab(dir);
        self.settle = Some(Instant::now() + SETTLE);
    }

    /// A, B, X and Y, with the keys the pad has always sent beside them.
    fn face(&mut self, name: &'static str) {
        let Some(front) = self.front() else { return };
        match name {
            // The keys every window understands.
            "b" => input::tap(0x1B),    // Escape
            "menu" => input::tap(0x0D), // Enter
            "r1" => input::tap(0x09),   // Tab
            "l1" => input::back(),
            // The menu key of whatever has the focus.
            "x" => input::context(),
            "a" => return self.invoke(front),
            "y" => return self.type_ask(),
            _ => return,
        }
        self.settle = Some(Instant::now() + SETTLE);
    }

    /// A: ask the control with the focus to do its thing, the way a click or
    /// Enter would. A button only a mouse can press takes Space.
    fn invoke(&mut self, front: isize) {
        self.settle = Some(Instant::now() + SETTLE);
        let Some(uia) = &self.uia else { return input::tap(0x0D) };
        unsafe {
            let focus = match uia.GetFocusedElement() {
                Ok(f) if f.CurrentProcessId().is_ok_and(|p| p as u32 == apps::owner(front)) => f,
                _ => return input::tap(0x0D),
            };
            let kind = focus.CurrentControlType().map(|t| t.0).unwrap_or(0);
            if text_field(kind) {
                if focus.SetFocus().is_ok() {
                    self.app.open_keyboard();
                }
                return;
            }
            let done = focus.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).and_then(|p| p.Invoke()).is_ok()
                || focus.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId).and_then(|p| p.Toggle()).is_ok()
                || focus.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.Select()).is_ok();
            if !done {
                input::tap(if matches!(kind, BUTTON | CHECKBOX | RADIO) { 0x20 } else { 0x0D });
            }
        }
    }

    /// Y: the keyboard belongs over a text field, the only place it is of
    /// use. Where Windows cannot tell, keep opening it: the player knows best.
    fn type_ask(&mut self) {
        let text = self.uia.as_ref().map(|uia| unsafe {
            match uia.GetFocusedElement() {
                Ok(f) => f.CurrentControlType().is_ok_and(|t| text_field(t.0)),
                Err(_) => true,
            }
        });
        if text.unwrap_or(true) {
            self.app.open_keyboard();
        }
    }

    /// Rings wherever the focus really is, or takes the frame away.
    fn look_again(&mut self) {
        let Some(front) = self.front() else { return self.frame.hide() };
        let (Some(uia), Some(cache)) = (&self.uia, &self.cache) else { return };
        unsafe {
            let Some(focus) = focused(uia, cache, front) else { return self.frame.hide() };
            if focus.rect != self.frame.rect {
                self.frame.show(focus.element, focus.rect);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(l: i32, t: i32, r: i32, b: i32) -> Rect {
        Rect { l, t, r, b }
    }

    #[test]
    fn nearest_walks_a_grid_like_a_tv_screen() {
        let mut cells = vec![];
        for y in 0..3 {
            for x in 0..3 {
                cells.push(rect(100 * x, 100 * y, 100 * x + 90, 100 * y + 90));
            }
        }
        // The button straight that way, not the diagonals.
        assert_eq!(nearest(&cells, cells[4], Dir::Right), Some(5));
        assert_eq!(nearest(&cells, cells[4], Dir::Down), Some(7));
        assert_eq!(nearest(&cells, cells[4], Dir::Left), Some(3));
        assert_eq!(nearest(&cells, cells[4], Dir::Up), Some(1));
        // From a corner, the near row, not the far column.
        assert_eq!(nearest(&cells, cells[0], Dir::Right), Some(1));
        assert_eq!(nearest(&cells, cells[0], Dir::Down), Some(3));
        // Nothing behind, and never the control we stand on.
        assert_eq!(nearest(&cells, cells[0], Dir::Up), None);
        assert_eq!(nearest(&cells, cells[8], Dir::Down), None);
        assert_eq!(nearest(&[cells[0]], cells[0], Dir::Right), None);
        assert_eq!(nearest(&[], cells[0], Dir::Down), None);
    }

    #[test]
    fn a_far_button_in_line_beats_a_near_one_away() {
        let here = rect(0, 0, 10, 10);
        let near_but_away = rect(100, 80, 110, 90);
        let far_but_in_line = rect(180, 0, 190, 10);
        // Counting the drift double keeps the walk on the row it was on.
        assert_eq!(nearest(&[near_but_away, far_but_in_line], here, Dir::Right), Some(1));
        // Turn the tables: nearer, and less astray, wins.
        let near_and_nearly_in_line = rect(100, 20, 110, 30);
        assert_eq!(nearest(&[far_but_in_line, near_and_nearly_in_line], here, Dir::Right), Some(1));
    }

    #[test]
    fn a_sidebar_of_wide_rows_is_walked_row_by_row() {
        // Rows with a small button at their right end, a page beside them.
        let row = |n: i32| rect(9, 47 + 41 * n, 335, 87 + 41 * n);
        let more = |n: i32| rect(301, 52 + 41 * n, 330, 82 + 41 * n);
        let all = [row(0), more(0), row(1), more(1), row(2), more(2), rect(532, 80, 700, 110), rect(532, 924, 1393, 952)];
        assert_eq!(nearest(&all, row(1), Dir::Down), Some(4));
        assert_eq!(nearest(&all, row(1), Dir::Up), Some(0));
        assert_eq!(nearest(&all, row(1), Dir::Right), Some(3));
        assert_eq!(nearest(&all, more(1), Dir::Down), Some(5));
        assert_eq!(nearest(&all, more(1), Dir::Left), Some(2));
        assert_eq!(nearest(&all, more(1), Dir::Right), Some(6));
        assert_eq!(nearest(&all, row(1), Dir::Left), None);
        // The first row is half under the buttons at the top.
        assert_eq!(nearest(&[row(0), more(0), rect(91, 35, 125, 70)], row(0), Dir::Up), Some(2));
    }

    #[test]
    fn invisible_boxes_are_not_stops() {
        let button = rect(10, 10, 40, 40);
        let all = [(rect(0, 0, 100, 50), TOOLBAR), (button, GROUP), (button, BUTTON), (rect(200, 0, 300, 50), GROUP), (rect(400, 0, 404, 50), THUMB)];
        let kept: Vec<usize> = (0..all.len()).filter(|&i| !wrapper(&all, i)).collect();
        // A box that holds nothing may be a text field: it stays.
        assert_eq!(kept, [2, 3]);
        // Two equal boxes never hide each other.
        let twins = [(button, GROUP), (button, GROUP)];
        assert_eq!((0..2).filter(|&i| !wrapper(&twins, i)).count(), 1);
    }

    fn decide(rects: &[Rect], from: Rect, kind: Option<i32>, dir: Dir) -> Step {
        plan(rects, from, kind, dir, arrows(kind.unwrap_or_default(), dir, matches!(kind, Some(ITEM | LIST)), false))
    }

    #[test]
    fn text_walks_to_controls_before_moving_the_caret() {
        let field = rect(0, 40, 100, 140);
        let child = rect(70, 80, 90, 100);
        let controls = [rect(0, 0, 100, 20), field, rect(0, 150, 100, 170), child];
        for kind in [EDIT, GROUP] {
            assert!(text_field(kind));
            assert_eq!(decide(&controls, field, Some(kind), Dir::Up), Step::Pick(0));
            assert_eq!(decide(&controls, field, Some(kind), Dir::Down), Step::Pick(2));
            assert_eq!(decide(&controls, field, Some(kind), Dir::Right), Step::Pick(3));
            assert_eq!(decide(&controls, field, Some(kind), Dir::Left), Step::Arrow);
            assert_eq!(decide(&[], field, Some(kind), Dir::Down), Step::Tab);
        }
    }

    #[test]
    fn a_stale_target_is_skipped_before_any_key_is_sent() {
        let here = rect(0, 0, 50, 20);
        let controls = [here, rect(0, 40, 50, 60), rect(0, 80, 50, 100)];
        assert_eq!(choose(&controls, here, Some(EDIT), Dir::Down, Arrows::Walk, |i| i == 2), Step::Pick(2));
        assert_eq!(choose(&controls, here, Some(EDIT), Dir::Down, Arrows::Walk, |_| false), Step::Tab);
        let list = [rect(0, 0, 50, 60), controls[2]];
        assert_eq!(choose(&list, here, Some(ITEM), Dir::Down, Arrows::Edge, |_| true), Step::Pick(1));
    }

    #[test]
    fn the_page_leaves_the_walk_to_its_children() {
        let page = rect(0, 0, 800, 600);
        let child = rect(50, 50, 100, 100);
        assert!(target(EDIT) && target(BUTTON) && !text_field(BUTTON));
        for kind in [DOCUMENT, WINDOW] {
            assert!(!target(kind));
            let from = origin(Some(kind), page, (75, 20));
            assert_eq!(decide(&[child], from, Some(kind), Dir::Down), Step::Pick(0));
            assert_eq!(decide(&[child], from, Some(kind), Dir::Up), Step::Stay);
        }
        assert_eq!(origin(Some(EDIT), child, (75, 20)), child);
        assert_eq!(origin(Some(EDIT), Rect::default(), (75, 20)), rect(75, 20, 75, 20));
    }

    #[test]
    fn the_first_and_last_items_let_the_walk_out() {
        let here = rect(0, 40, 100, 60);
        let controls = [rect(0, 0, 100, 20), here, rect(0, 80, 100, 100)];
        for kind in [ITEM, LIST, MENUITEM, COMBO] {
            let step = |pos, dir| {
                let edge = at_end(pos, 1.0, 3.0, forward(dir));
                plan(&controls, here, Some(kind), dir, arrows(kind, dir, true, edge))
            };
            assert_eq!(step(1.0, Dir::Up), Step::Pick(0));
            assert_eq!(step(1.0, Dir::Down), Step::Arrow);
            assert_eq!(step(2.0, Dir::Up), Step::Arrow);
            assert_eq!(step(3.0, Dir::Down), Step::Pick(2));
        }
        for kind in [TAB, TABITEM, SLIDER, MENUBAR] {
            let right = [rect(120, 40, 180, 60)];
            let step = |edge| plan(&right, here, Some(kind), Dir::Right, arrows(kind, Dir::Right, false, edge));
            assert_eq!(step(false), Step::Arrow);
            assert_eq!(step(true), Step::Pick(0));
        }
        assert_eq!(plan(&[here], here, Some(ITEM), Dir::Down, Arrows::Edge), Step::Tab);
    }

    #[test]
    fn a_menu_and_a_slider_keep_their_arrows() {
        let here = rect(0, 0, 100, 20);
        let below = [rect(0, 50, 100, 70)];
        assert_eq!(decide(&below, here, Some(EDIT), Dir::Down), Step::Pick(0));
        assert_eq!(decide(&below, here, Some(MENUITEM), Dir::Down), Step::Arrow);
        assert_eq!(decide(&below, here, Some(COMBO), Dir::Right), Step::Arrow);
        // A slider keeps left and right, and lets the up and down go.
        let slider = rect(0, 0, 200, 10);
        assert_eq!(decide(&below, slider, Some(SLIDER), Dir::Right), Step::Arrow);
        assert_eq!(decide(&below, slider, Some(SLIDER), Dir::Down), Step::Pick(0));
    }

    #[test]
    fn a_window_that_says_nothing_gets_the_keyboard_habits() {
        let alone = rect(0, 0, 100, 20);
        // No controls to speak of: Tab, the way a computer does it.
        assert_eq!(decide(&[], alone, None, Dir::Right), Step::Tab);
        assert_eq!(decide(&[], alone, Some(BUTTON), Dir::Up), Step::Tab);
        assert_eq!(decide(&[], alone, Some(COMBO), Dir::Up), Step::Tab);
        // A list with nothing that way keeps its arrows: it scrolls.
        let list = rect(0, 0, 100, 20);
        let above = [rect(0, -100, 100, -80)];
        assert_eq!(decide(&above, list, Some(LIST), Dir::Down), Step::Arrow);
        // A plain button at the edge of the window: nowhere to go.
        assert_eq!(decide(&above, alone, Some(BUTTON), Dir::Down), Step::Stay);
        // And with nothing known at all, walking still does something.
        assert_eq!(decide(&above, alone, None, Dir::Up), Step::Pick(0));
    }

    #[test]
    fn a_run_of_moves_leaves_only_the_newest() {
        let asks = vec![
            Ask::Walk(Dir::Up),
            Ask::Walk(Dir::Right),
            Ask::Face("a"),
            Ask::Walk(Dir::Down),
            Ask::Walk(Dir::Left),
            Ask::Aside,
        ];
        let kept = squeezed(asks);
        assert_eq!(kept.len(), 4);
        assert!(matches!(kept[0], Ask::Walk(Dir::Right)));
        assert!(matches!(kept[1], Ask::Face("a")));
        assert!(matches!(kept[2], Ask::Walk(Dir::Left)));
        assert!(matches!(kept[3], Ask::Aside));
    }
}
