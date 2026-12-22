use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

pub fn listen(count: usize, mut failed: impl FnMut(usize), mut pressed: impl FnMut(usize)) {
    for index in 0..count {
        let key = u32::from(b'1') + index as u32;
        let modifiers = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        if unsafe { RegisterHotKey(None, index as i32, modifiers, key) }.is_err() {
            failed(index);
        }
    }
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if message.message == WM_HOTKEY {
            pressed(message.wParam.0);
        }
    }
}
