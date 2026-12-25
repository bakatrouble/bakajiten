//! macOS: the child window is attached to the parent, and moves, stacks and
//! minimises with it.

use objc2_app_kit::{NSView, NSWindowOrderingMode};

pub fn attach(child: usize, parent: usize) {
    // SAFETY: both are the `NSView`s of live windows, used on the main thread
    // (iced runs this on its event loop).
    let (child, parent) = unsafe { (&*(child as *const NSView), &*(parent as *const NSView)) };
    if let (Some(child), Some(parent)) = (child.window(), parent.window()) {
        unsafe { parent.addChildWindow_ordered(&child, NSWindowOrderingMode::Above) };
    }
}
