//! Makes a window the transient child of another one, so the desktop keeps
//! them together (one task bar entry, stacked above the parent). iced 0.14
//! has no parent option, so this uses the raw window handles after the child
//! exists: `xdg-foreign` on Wayland, `WM_TRANSIENT_FOR` on X11, the owner on
//! Windows and `addChildWindow` on macOS.

use iced::{Task, window};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

#[cfg(all(unix, not(target_os = "macos")))]
mod wayland;
#[cfg(all(unix, not(target_os = "macos")))]
mod x11;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod win;

/// What a window is made of natively, as plain numbers so it can cross threads.
#[derive(Clone, Copy, Debug)]
pub enum Native {
    Wayland { display: usize, surface: usize },
    X11 { window: u32 },
    Win32 { hwnd: isize },
    AppKit { view: usize },
    Other,
}

fn native(w: &dyn window::Window) -> Native {
    let (Ok(window), Ok(display)) = (w.window_handle(), w.display_handle()) else {
        return Native::Other;
    };
    match (window.as_raw(), display.as_raw()) {
        (RawWindowHandle::Wayland(s), RawDisplayHandle::Wayland(d)) => Native::Wayland { display: d.display.as_ptr() as usize, surface: s.surface.as_ptr() as usize },
        (RawWindowHandle::Xlib(x), _) => Native::X11 { window: x.window as u32 },
        (RawWindowHandle::Xcb(x), _) => Native::X11 { window: x.window.get() },
        (RawWindowHandle::Win32(h), _) => Native::Win32 { hwnd: h.hwnd.get() },
        (RawWindowHandle::AppKit(h), _) => Native::AppKit { view: h.ns_view.as_ptr() as usize },
        _ => Native::Other,
    }
}

fn attach(child: Native, parent: Native) {
    match (child, parent) {
        #[cfg(all(unix, not(target_os = "macos")))]
        (Native::Wayland { display, surface: c }, Native::Wayland { surface: p, .. }) => wayland::attach(display, c, p),
        #[cfg(all(unix, not(target_os = "macos")))]
        (Native::X11 { window: c }, Native::X11 { window: p }) => x11::attach(c, p),
        #[cfg(windows)]
        (Native::Win32 { hwnd: c }, Native::Win32 { hwnd: p }) => win::attach(c, p),
        #[cfg(target_os = "macos")]
        (Native::AppKit { view: c }, Native::AppKit { view: p }) => mac::attach(c, p),
        _ => {}
    }
}

/// Makes `child` a transient child of `parent`. Best effort: a platform
/// without a way to do it, or a failed call, leaves the window as it is.
pub fn child_of(child: window::Id, parent: window::Id) -> Task<()> {
    window::run(parent, native).then(move |p| window::run(child, move |w| attach(native(w), p)))
}
