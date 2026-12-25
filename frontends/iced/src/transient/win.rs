//! Windows: the parent becomes the owner of the child, which then stays
//! above it, hides with it and has no task bar button of its own.

use windows_sys::Win32::UI::WindowsAndMessaging::{GWLP_HWNDPARENT, SetWindowLongPtrW};

pub fn attach(child: isize, parent: isize) {
    // SAFETY: both are window handles of live windows of this process.
    unsafe {
        SetWindowLongPtrW(child as _, GWLP_HWNDPARENT, parent);
    }
}
