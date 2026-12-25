//! Wayland: `xdg-foreign` (v2). winit keeps its `xdg_toplevel` to itself, so
//! the parent surface is exported and the child is made a child of the
//! import, over a second view of the same connection.

use std::sync::Mutex;

use wayland_backend::client::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::xdg::foreign::zv2::client::zxdg_exported_v2::{self, ZxdgExportedV2};
use wayland_protocols::xdg::foreign::zv2::client::zxdg_exporter_v2::ZxdgExporterV2;
use wayland_protocols::xdg::foreign::zv2::client::zxdg_imported_v2::ZxdgImportedV2;
use wayland_protocols::xdg::foreign::zv2::client::zxdg_importer_v2::ZxdgImporterV2;

#[derive(Default)]
struct State {
    handle: Option<String>,
}

/// The export and import of the last attach: both must outlive the call.
static LIVE: Mutex<Option<(ZxdgExportedV2, ZxdgImportedV2)>> = Mutex::new(None);

pub fn attach(display: usize, child: usize, parent: usize) {
    // SAFETY: the pointers are the live `wl_display` and `wl_surface`s that
    // winit owns for these windows; the foreign backend does not close them.
    // No xdg-foreign, or a protocol error: the dialog stays a plain window.
    let _ = unsafe { run(display, child, parent) };
}

unsafe fn surface(conn: &Connection, ptr: usize) -> Option<WlSurface> {
    let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), ptr as *mut _) }.ok()?;
    WlSurface::from_id(conn, id).ok()
}

unsafe fn run(display: usize, child: usize, parent: usize) -> Option<()> {
    let backend = unsafe { Backend::from_foreign_display(display as *mut _) };
    let conn = Connection::from_backend(backend);
    let (globals, mut queue) = registry_queue_init::<State>(&conn).ok()?;
    let qh = queue.handle();
    let exporter: ZxdgExporterV2 = globals.bind(&qh, 1..=1, ()).ok()?;
    let importer: ZxdgImporterV2 = globals.bind(&qh, 1..=1, ()).ok()?;
    let (parent, child) = unsafe { (surface(&conn, parent)?, surface(&conn, child)?) };
    let exported = exporter.export_toplevel(&parent, &qh, ());
    let mut state = State::default();
    queue.roundtrip(&mut state).ok()?;
    let handle = state.handle.take()?;
    let imported = importer.import_toplevel(handle, &qh, ());
    imported.set_parent_of(&child);
    queue.roundtrip(&mut state).ok()?;
    *LIVE.lock().ok()? = Some((exported, imported));
    Some(())
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ZxdgExporterV2, ()> for State {
    fn event(_: &mut Self, _: &ZxdgExporterV2, _: <ZxdgExporterV2 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ZxdgImporterV2, ()> for State {
    fn event(_: &mut Self, _: &ZxdgImporterV2, _: <ZxdgImporterV2 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ZxdgImportedV2, ()> for State {
    fn event(_: &mut Self, _: &ZxdgImportedV2, _: <ZxdgImportedV2 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ZxdgExportedV2, ()> for State {
    fn event(state: &mut Self, _: &ZxdgExportedV2, event: zxdg_exported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_exported_v2::Event::Handle { handle } = event {
            state.handle = Some(handle);
        }
    }
}
