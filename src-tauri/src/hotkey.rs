//! Ctrl + Alt + Home does what the Home button of a controller does, in any game.

use crate::{pad::Guide, App};
use std::{sync::Arc, thread};
use windows::Win32::UI::{
    Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_HOME},
    WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY},
};

pub fn listen(app: Arc<App>) {
    thread::spawn(move || unsafe {
        // Another program may own the same keys. The controller still works, so just go without.
        if RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_HOME.0 as u32).is_err() {
            return;
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == WM_HOTKEY {
                app.guide(Guide::Menu, "key");
            }
        }
    });
}
