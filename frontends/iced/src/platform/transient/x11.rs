//! X11: `WM_TRANSIENT_FOR` on the child names the parent.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, PropMode};
use x11rb::wrapper::ConnectionExt;

pub fn attach(child: u32, parent: u32) {
    let Ok((conn, _)) = x11rb::connect(None) else { return };
    let set = conn.change_property32(PropMode::REPLACE, child, AtomEnum::WM_TRANSIENT_FOR, AtomEnum::WINDOW, &[parent]);
    if set.is_ok() {
        let _ = conn.flush();
    }
}
