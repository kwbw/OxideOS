use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

/// Only alter the borderless window belonging to this instance.
pub fn shape(
    frame: &eframe::Frame,
    expanded: bool,
    opaque: bool,
    previous: &mut Option<(i32, i32, bool, bool)>,
) {
    let Ok(handle) = frame.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return;
    };
    let hwnd = win.hwnd.get() as HWND;
    let mut rect = RECT::default();
    unsafe {
        if GetClientRect(hwnd, &mut rect) == 0 {
            return;
        }
        let size = (rect.right, rect.bottom, expanded, opaque);
        if Some(size) == *previous || rect.bottom <= 0 || rect.right <= 0 {
            return;
        }
        let diameter = if expanded { 44 } else { rect.bottom };
        let region = CreateRoundRectRgn(0, 0, rect.right + 1, rect.bottom + 1, diameter, diameter);
        if !region.is_null() && SetWindowRgn(hwnd, region, 1) == 0 {
            // Ownership passes to Windows only on success.
            DeleteObject(region);
        }
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if style & WS_EX_LAYERED == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, (style | WS_EX_LAYERED) as i32);
        }
        let alpha = if opaque || expanded { 255 } else { 229 };
        if SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA) == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, style as i32);
        }
        #[cfg(feature = "vm-check")]
        if std::env::var("OXIDE_VM_CHECK").as_deref() == Ok("1") {
            let mut observed = 0;
            assert_ne!(
                GetLayeredWindowAttributes(
                    hwnd,
                    std::ptr::null_mut(),
                    &mut observed,
                    std::ptr::null_mut()
                ),
                0
            );
            assert_eq!(observed, alpha);
            let copy = CreateRectRgn(0, 0, 0, 0);
            assert!(!copy.is_null());
            assert_ne!(GetWindowRgn(hwnd, copy), 0);
            assert_eq!(PtInRegion(copy, 0, 0), 0);
            assert_ne!(PtInRegion(copy, rect.right / 2, rect.bottom / 2), 0);
            DeleteObject(copy);
        }
        *previous = Some(size);
    }
}

/// Standard Windows shortcuts, only in response to an explicit button click.
pub fn shell(search: bool) -> bool {
    let (modifier, key) = if search {
        (VK_LWIN, VK_S)
    } else {
        (VK_CONTROL, VK_ESCAPE)
    };
    unsafe {
        if [VK_LWIN, VK_RWIN, VK_CONTROL, VK_MENU, VK_SHIFT]
            .iter()
            .any(|k| GetAsyncKeyState(*k as i32) < 0)
        {
            return false;
        }
        let input = [
            (modifier, false),
            (key, false),
            (key, true),
            (modifier, true),
        ]
        .map(|(code, up)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: code,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    ..Default::default()
                },
            },
        });
        SendInput(4, input.as_ptr(), size_of::<INPUT>() as i32) == 4
    }
}
