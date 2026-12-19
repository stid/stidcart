//! The stidcart desktop app's Rust side: the commands the window calls.
//!
//! File reading and the wire format live here, not in the core (MAP: the core holds no I/O policy
//! and no serde). The values themselves come from `stidcart_core::listing`, which `list` renders
//! too, so the window and the command line cannot disagree (D-032). The open cart is a
//! [`document::Document`], held here for the one window (D-035).

pub mod document;
pub mod hex;
mod menu;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use stidcart_core::listing::{self, Listing, Row};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use document::{Document, DocumentDto, Edit};
use hex::{HexEntryLineDto, HexInfoDto, HexLineDto};

/// A listing as the frontend receives it. Mirrored by `Listing` in `gui/src/lib/types.ts` and
/// pinned by the golden JSON in `gui/src/lib/fixtures/` (`tests/contract.rs`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingDto {
    pub cart: String,
    pub built_by: String,
    /// The C64-side menu the cart boots into, as `listing` names it (D-038).
    pub menu: String,
    pub rows: Vec<RowDto>,
    /// The cart's folders in order, empty ones included (D-063).
    pub folders: Vec<String>,
    pub free: usize,
    pub free_text: String,
    /// Metadata records dropped because their entry no longer matches (AC-154).
    pub meta_dropped: usize,
    /// Why the cart's metadata is kept as stored, when it is (D-055).
    pub meta_kept: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowDto {
    pub index: usize,
    pub name: String,
    pub flags: String,
    pub kind: String,
    /// The kind's family, which picks the type badge's colour (D-045).
    pub family: String,
    pub bank: String,
    pub layout: String,
    pub size: String,
    /// The exact size the `size` text rounds, shown on hover (D-044).
    pub size_bytes: usize,
    /// The entry's metadata, each empty when not set (D-054).
    pub title: String,
    pub year: String,
    pub author: String,
    pub note: String,
    pub folder: String,
}

impl From<&Listing> for ListingDto {
    fn from(l: &Listing) -> Self {
        ListingDto {
            cart: l.cart.clone(),
            built_by: l.built_by.clone(),
            menu: l.menu.clone(),
            rows: l.rows.iter().map(RowDto::from).collect(),
            folders: l.folders.clone(),
            free: l.free,
            free_text: l.free_text(),
            meta_dropped: l.meta_dropped,
            meta_kept: l.meta_kept.clone(),
        }
    }
}

impl From<&Row> for RowDto {
    fn from(r: &Row) -> Self {
        RowDto {
            index: r.index,
            name: r.name.clone(),
            flags: r.flags.clone(),
            kind: r.kind.to_string(),
            family: r.family.to_string(),
            bank: r.bank.clone(),
            layout: r.layout.clone(),
            size: r.size.clone(),
            size_bytes: r.size_bytes,
            title: r.title.clone(),
            year: r.year.clone(),
            author: r.author.clone(),
            note: r.note.clone(),
            folder: r.folder.clone(),
        }
    }
}

/// Read a cartridge and describe it. Only reads: the file is never opened for writing.
///
/// Errors are the text `list` prints after `stidcart: `, so a refusal reads the same in both.
pub fn open(path: &Path) -> Result<ListingDto, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("reading '{}': {e}", path.display()))?;
    let listing = listing::describe(&bytes).map_err(|e| e.to_string())?;
    Ok(ListingDto::from(&listing))
}

/// What the window's commands share: the open cart, and whether quitting has been cleared.
#[derive(Default)]
struct AppState {
    doc: Mutex<Option<Document>>,
    /// The entry selected in the listing, which a hex window opened later starts at.
    selected: Mutex<Option<usize>>,
    /// Set once the user has answered the unsaved-changes prompt (or there was nothing to ask), so
    /// the exit that follows a close or `exit_app` is not stopped and asked about a second time.
    exit_allowed: AtomicBool,
}

impl AppState {
    /// The open cart. A poisoned lock is taken over rather than propagated: nothing here holds
    /// the lock across a step that can leave the document half-changed.
    fn doc(&self) -> MutexGuard<'_, Option<Document>> {
        self.doc.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The label of the hex viewer's window, which `capabilities/hex.json` names too.
const HEX_WINDOW: &str = "hex";

/// The open cart is another one, or another step of it: bring the native menu and an open hex
/// window in line. The event goes nowhere when that window is closed.
fn changed(app: &AppHandle, doc: Option<&DocumentDto>) {
    menu::sync(app, doc);
    let _ = app.emit_to(HEX_WINDOW, "hex-changed", ());
}

/// Show the hex viewer: bring its window forward, or open it.
pub(crate) fn show_hex_window(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(HEX_WINDOW) {
        window.unminimize()?;
        return window.set_focus();
    }
    // The same page as the editor; `main.ts` mounts the hex view by the window's label.
    WebviewWindowBuilder::new(app, HEX_WINDOW, WebviewUrl::App("index.html".into()))
        .title("Hex Viewer")
        .inner_size(760.0, 640.0)
        .min_inner_size(720.0, 320.0)
        .build()?;
    Ok(())
}

/// Run `f` on the open cart and answer with its new state, keeping the menu in step with it.
fn with_doc(
    app: &AppHandle,
    state: &State<AppState>,
    f: impl FnOnce(&mut Document) -> Result<(), String>,
) -> Result<DocumentDto, String> {
    let mut guard = state.doc();
    let doc = guard.as_mut().ok_or("no cartridge is open")?;
    f(doc)?;
    let dto = doc.dto();
    changed(app, Some(&dto));
    Ok(dto)
}

#[tauri::command]
fn open_document(
    path: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<DocumentDto, String> {
    let mut guard = state.doc();
    match Document::open(Path::new(&path)) {
        Ok(doc) => {
            let dto = guard.insert(doc).dto();
            changed(&app, Some(&dto));
            Ok(dto)
        }
        Err(e) => {
            // The window now shows this refusal, not the cart before it.
            *guard = None;
            changed(&app, None);
            Err(e)
        }
    }
}

#[tauri::command]
fn new_document(app: AppHandle, state: State<AppState>) -> DocumentDto {
    let dto = state.doc().insert(Document::new()).dto();
    changed(&app, Some(&dto));
    dto
}

#[tauri::command]
fn apply_edit(edit: Edit, app: AppHandle, state: State<AppState>) -> Result<DocumentDto, String> {
    with_doc(&app, &state, |d| d.apply(edit))
}

#[tauri::command]
fn undo(app: AppHandle, state: State<AppState>) -> Result<DocumentDto, String> {
    with_doc(&app, &state, |d| {
        d.undo();
        Ok(())
    })
}

#[tauri::command]
fn redo(app: AppHandle, state: State<AppState>) -> Result<DocumentDto, String> {
    with_doc(&app, &state, |d| {
        d.redo();
        Ok(())
    })
}

#[tauri::command]
fn save_document(app: AppHandle, state: State<AppState>) -> Result<DocumentDto, String> {
    with_doc(&app, &state, Document::save)
}

#[tauri::command]
fn save_document_as(
    path: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<DocumentDto, String> {
    with_doc(&app, &state, |d| d.save_as(Path::new(&path)))
}

/// The file name the save dialog proposes for exporting the entry at `index`.
#[tauri::command]
fn export_name(index: usize, state: State<AppState>) -> Result<String, String> {
    let guard = state.doc();
    guard
        .as_ref()
        .ok_or("no cartridge is open")?
        .export_name(index)
}

/// Write the entry at `index` to `path` as the file `extract` writes. The cart is not changed.
#[tauri::command]
fn export_entry(index: usize, path: String, state: State<AppState>) -> Result<(), String> {
    let guard = state.doc();
    guard
        .as_ref()
        .ok_or("no cartridge is open")?
        .export(index, Path::new(&path))
}

/// The hex window's description of the open cart, at the step the editor is on.
#[tauri::command]
fn hex_info(state: State<AppState>) -> Result<HexInfoDto, String> {
    let selected = *state
        .selected
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let guard = state.doc();
    hex::info(guard.as_ref().ok_or("no cartridge is open")?, selected)
}

#[tauri::command]
fn hex_lines(
    first: usize,
    count: usize,
    state: State<AppState>,
) -> Result<Vec<HexLineDto>, String> {
    let guard = state.doc();
    hex::lines(guard.as_ref().ok_or("no cartridge is open")?, first, count)
}

#[tauri::command]
fn hex_entry_lines(
    entry: usize,
    first: usize,
    count: usize,
    state: State<AppState>,
) -> Result<Vec<HexEntryLineDto>, String> {
    let guard = state.doc();
    hex::entry_lines(
        guard.as_ref().ok_or("no cartridge is open")?,
        entry,
        first,
        count,
    )
}

/// The listing's selection changed: remember it, and move an open hex window there.
#[tauri::command]
fn hex_select(entry: Option<usize>, app: AppHandle, state: State<AppState>) {
    *state
        .selected
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = entry;
    let _ = app.emit_to(HEX_WINDOW, "hex-goto", entry);
}

/// Show the hex viewer at an entry. Async, because a window built inside a synchronous command
/// deadlocks on Windows.
#[tauri::command]
async fn show_hex(entry: usize, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    *state
        .selected
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(entry);
    show_hex_window(&app).map_err(|e| format!("opening the hex viewer: {e}"))?;
    // A window just built is not listening yet; it starts at the remembered selection instead.
    let _ = app.emit_to(HEX_WINDOW, "hex-goto", Some(entry));
    Ok(())
}

/// A menu shortcut typed in a window. On Windows the webview holds the keyboard and the menu's
/// accelerators never see a key, so the page sends the item's id and it is handled as a click on
/// that item (`forwardMenuKeys` in gui/src/lib/platform.ts). Async, because the hex viewer's item
/// builds a window (see `show_hex`).
#[tauri::command]
async fn menu_key(id: String, app: AppHandle) {
    menu::activate(&app, &id);
}

/// The unsaved-changes question has been answered; let the window close.
#[tauri::command]
fn allow_exit(state: State<AppState>) {
    state.exit_allowed.store(true, Ordering::SeqCst);
}

/// Quit, once the window has asked about unsaved changes.
#[tauri::command]
fn exit_app(app: AppHandle, state: State<AppState>) {
    state.exit_allowed.store(true, Ordering::SeqCst);
    app.exit(0);
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .setup(|app| Ok(menu::install(app.handle())?))
        // The hex viewer shows the editor's cart, so it goes when the editor's window does.
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, WindowEvent::Destroyed) {
                if let Some(hex) = window.app_handle().get_webview_window(HEX_WINDOW) {
                    let _ = hex.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            open_document,
            new_document,
            apply_edit,
            undo,
            redo,
            save_document,
            save_document_as,
            export_name,
            export_entry,
            hex_info,
            hex_lines,
            hex_entry_lines,
            hex_select,
            show_hex,
            menu_key,
            allow_exit,
            exit_app
        ])
        .build(tauri::generate_context!())
        .expect("error while building the stidcart app")
        .run(|app, event| {
            // An exit request with no code (closing the last window by a path the window did not
            // clear) while there are unsaved changes is stopped and handed to the window, which
            // asks and then calls `exit_app`, or doesn't. An exit with a code is `exit_app`'s own
            // and always goes through. ⌘Q never arrives here: it is the menu's own Quit item
            // (menu.rs), because the predefined one sends `terminate:`, which skips this event.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                let state = app.state::<AppState>();
                let dirty = state.doc().as_ref().is_some_and(|d| d.is_dirty());
                if dirty && !state.exit_allowed.load(Ordering::SeqCst) {
                    api.prevent_exit();
                    let _ = app.emit("exit-requested", ());
                }
            }
        });
}
