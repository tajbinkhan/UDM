//! The windows' labels, and opening, closing and hiding them (AGENTS.md
//! section 7.3). Only this module makes labels, and only the shell opens
//! windows.

use std::collections::BTreeSet;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use udm_domain::download::Status;
use udm_domain::id::DownloadId;

use crate::i18n::Language;
use crate::state::AppState;

/// A window kind's label for one download.
type MakeLabel = fn(DownloadId) -> Label;

/// Every window the shell opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Label {
    Main,
    AddUrl,
    /// Download File Info for one download.
    SaveAs(DownloadId),
    /// A download's progress window.
    Download(DownloadId),
    /// Download complete.
    Done(DownloadId),
    Remove,
    About,
    Options,
    Scheduler,
    Grabber,
    Batch,
    Links,
    /// A download's properties.
    Properties(DownloadId),
    DropTarget,
    Login,
    Countdown,
    Refresh,
    Password,
    PickLinks,
    PickVideos,
    Gallery,
    /// The files inside a zip download.
    ZipPreview,
    /// The offer to keep a download in the browser.
    Exception,
}

impl Label {
    pub fn parse(text: &str) -> Option<Label> {
        match text {
            "main" => return Some(Label::Main),
            "add-url" => return Some(Label::AddUrl),
            "remove" => return Some(Label::Remove),
            "about" => return Some(Label::About),
            "options" => return Some(Label::Options),
            "scheduler" => return Some(Label::Scheduler),
            "grabber" => return Some(Label::Grabber),
            "batch" => return Some(Label::Batch),
            "links" => return Some(Label::Links),
            "drop-target" => return Some(Label::DropTarget),
            "login" => return Some(Label::Login),
            "countdown" => return Some(Label::Countdown),
            "refresh" => return Some(Label::Refresh),
            "password" => return Some(Label::Password),
            "pick-links" => return Some(Label::PickLinks),
            "pick-videos" => return Some(Label::PickVideos),
            "gallery" => return Some(Label::Gallery),
            "zip-preview" => return Some(Label::ZipPreview),
            "exception" => return Some(Label::Exception),
            _ => {}
        }
        let kinds: [(&str, MakeLabel); 4] = [
            ("save-as-", Label::SaveAs),
            ("download-", Label::Download),
            ("done-", Label::Done),
            ("properties-", Label::Properties),
        ];
        kinds.iter().find_map(|(prefix, make)| {
            let id = text.strip_prefix(prefix)?.parse().ok()?;
            Some(make(DownloadId::new(id)))
        })
    }

    /// The page the window loads, one per window kind.
    fn page(self) -> &'static str {
        match self {
            Label::Main => "main.html",
            Label::AddUrl => "add-url.html",
            Label::SaveAs(_) => "save-as.html",
            Label::Download(_) => "download.html",
            Label::Done(_) => "done.html",
            Label::Remove => "remove.html",
            Label::About => "about.html",
            Label::Options => "options.html",
            Label::Scheduler => "scheduler.html",
            Label::Grabber => "grabber.html",
            Label::Batch => "batch.html",
            Label::Links => "links.html",
            Label::Properties(_) => "properties.html",
            Label::DropTarget => "drop-target.html",
            Label::Login => "login.html",
            Label::Countdown => "countdown.html",
            Label::Refresh => "refresh.html",
            Label::Password => "password.html",
            Label::PickLinks => "pick-links.html",
            Label::PickVideos => "pick-videos.html",
            Label::Gallery => "gallery.html",
            Label::ZipPreview => "zip-preview.html",
            Label::Exception => "exception.html",
        }
    }

    /// The window's inner size, as the window it follows has it.
    fn size(self) -> (f64, f64) {
        match self {
            Label::Main => (814.0, 435.0),
            Label::AddUrl => (566.0, 96.0),
            Label::SaveAs(_) => (576.0, 206.0),
            Label::Download(_) => (552.0, 248.0),
            Label::Done(_) => (462.0, 212.0),
            Label::Remove => (423.0, 170.0),
            Label::About => (396.0, 378.0),
            Label::Options => (436.0, 505.0),
            Label::Scheduler => (657.0, 464.0),
            Label::Grabber => (615.0, 388.0),
            Label::Batch => (480.0, 375.0),
            Label::Links => (814.0, 553.0),
            Label::Properties(_) => (483.0, 398.0),
            Label::DropTarget => (48.0, 48.0),
            Label::Login => (400.0, 210.0),
            Label::Countdown => (400.0, 150.0),
            Label::Refresh => (480.0, 200.0),
            Label::Password => (380.0, 160.0),
            Label::PickLinks => (760.0, 480.0),
            Label::PickVideos => (640.0, 440.0),
            Label::Gallery => (700.0, 480.0),
            Label::ZipPreview => (520.0, 400.0),
            Label::Exception => (460.0, 200.0),
        }
    }

    fn title(self, lang: &'static Language) -> String {
        lang.tr(match self {
            Label::Main => "UDM",
            Label::AddUrl => "Enter new address to download",
            Label::SaveAs(_) => "Download File Info",
            Label::Download(_) => "Download status",
            Label::Done(_) => "Download complete",
            Label::Remove => "Confirm deletion of downloads",
            Label::About => "About UDM",
            Label::Options => "UDM Configuration",
            Label::Scheduler => "Scheduler",
            Label::Grabber => "UDM Site Grabber",
            Label::Batch => "Batch download",
            Label::Links => "Batch download from clipboard",
            Label::Properties(_) => "File Properties",
            Label::DropTarget => "UDM",
            Label::Login => "Login",
            Label::Countdown => "UDM",
            Label::Refresh => "New link",
            Label::Password => "Package password",
            Label::PickLinks => "Download links",
            Label::PickVideos => "Download videos",
            Label::Gallery => "Download gallery",
            Label::ZipPreview => "Preview",
            Label::Exception => "Keep it in the browser?",
        })
        .to_string()
    }
}

impl std::fmt::Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Label::Main => write!(f, "main"),
            Label::AddUrl => write!(f, "add-url"),
            Label::SaveAs(id) => write!(f, "save-as-{}", id.get()),
            Label::Download(id) => write!(f, "download-{}", id.get()),
            Label::Done(id) => write!(f, "done-{}", id.get()),
            Label::Remove => write!(f, "remove"),
            Label::About => write!(f, "about"),
            Label::Options => write!(f, "options"),
            Label::Scheduler => write!(f, "scheduler"),
            Label::Grabber => write!(f, "grabber"),
            Label::Batch => write!(f, "batch"),
            Label::Links => write!(f, "links"),
            Label::Properties(id) => write!(f, "properties-{}", id.get()),
            Label::DropTarget => write!(f, "drop-target"),
            Label::Login => write!(f, "login"),
            Label::Countdown => write!(f, "countdown"),
            Label::Refresh => write!(f, "refresh"),
            Label::Password => write!(f, "password"),
            Label::PickLinks => write!(f, "pick-links"),
            Label::PickVideos => write!(f, "pick-videos"),
            Label::Gallery => write!(f, "gallery"),
            Label::ZipPreview => write!(f, "zip-preview"),
            Label::Exception => write!(f, "exception"),
        }
    }
}

/// The windows the state asks for: Download File Info for each download
/// waiting for it, the progress and completion windows it keeps, and
/// Confirm deletion while it asks.
pub fn wanted(state: &AppState) -> BTreeSet<Label> {
    let mut out = BTreeSet::new();
    for e in state.table.entries() {
        if e.status == Status::Confirming && !state.answered.contains(&e.id) {
            out.insert(Label::SaveAs(e.id));
        }
    }
    out.extend(state.progress.iter().map(|id| Label::Download(*id)));
    out.extend(state.done.iter().map(|id| Label::Done(*id)));
    if !state.to_remove.is_empty() {
        out.insert(Label::Remove);
    }
    if state.links.is_some() {
        out.insert(Label::Links);
    }
    out.extend(state.properties.iter().map(|id| Label::Properties(*id)));
    if state.settings.as_ref().is_some_and(|s| s.drop_target) {
        out.insert(Label::DropTarget);
    }
    let a = &state.asks;
    for (on, label) in [
        (!a.login_wanted.is_empty(), Label::Login),
        (a.countdown.is_some(), Label::Countdown),
        (a.refresh.is_some(), Label::Refresh),
        (a.password.is_some(), Label::Password),
        (a.links.is_some(), Label::PickLinks),
        (a.videos.is_some(), Label::PickVideos),
        (a.gallery.is_some(), Label::Gallery),
        (state.files.zip.is_some(), Label::ZipPreview),
        (state.files.exception.is_some(), Label::Exception),
    ] {
        if on {
            out.insert(label);
        }
    }
    out
}

/// Whether a window may go to `url`: the bundled app only, or Vite's dev
/// server while the frontend is not embedded.
fn stays_in_app(url: &tauri::Url) -> bool {
    match (url.scheme(), url.host_str()) {
        ("tauri", Some("localhost")) => true,
        ("http" | "https", Some("tauri.localhost")) => true,
        ("http", Some("localhost")) => cfg!(not(feature = "embed")) && url.port() == Some(1420),
        _ => false,
    }
}

/// The interface size windows open at, in percent. The actor sets it from
/// the settings each time it publishes; a window opened before the first
/// settings arrive opens at 100%.
static ZOOM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);

/// Open later windows at this interface size, in percent.
pub fn set_zoom(percent: u32) {
    ZOOM.store(percent, std::sync::atomic::Ordering::Relaxed);
}

/// A torrent's download window, with its tabs of files, peers, trackers,
/// pieces and seeding, and its Download File Info, with its file list.
const TORRENT_DOWNLOAD: (f64, f64) = (700.0, 400.0);
const TORRENT_SAVE_AS: (f64, f64) = (576.0, 432.0);

/// The size window `label` opens at: a torrent's windows are larger.
pub fn size(state: &AppState, label: Label) -> (f64, f64) {
    let torrent = |id: DownloadId| state.table.get(id).is_some_and(|e| e.torrent.is_some());
    match label {
        Label::Download(id) if torrent(id) => TORRENT_DOWNLOAD,
        Label::SaveAs(id) if torrent(id) => TORRENT_SAVE_AS,
        _ => label.size(),
    }
}

/// Whether window `label`, which the state just asked for, opens in front of
/// the program the user is in and takes the keyboard: what a download sent
/// from the browser brings up, Download File Info, the pickers and its
/// progress window. The rest open without taking the keyboard from whatever
/// the user is typing in, as do the windows of downloads a queue starts.
pub fn comes_forward(state: &AppState, label: Label) -> bool {
    match label {
        Label::SaveAs(_) | Label::PickLinks | Label::PickVideos | Label::Gallery => true,
        Label::Download(id) => {
            state.table.get(id).is_some_and(|e| e.from_browser)
                && udm_domain::queue::queue_of(&state.queues, id).is_none()
        }
        _ => false,
    }
}

/// Open the window `label` in front, or bring it forward when it is open.
pub fn open(app: &AppHandle, label: Label, lang: &'static Language) -> Result<WebviewWindow, tauri::Error> {
    let w = open_sized(app, label, lang, label.size())?;
    activate(&w);
    Ok(w)
}

/// Open the window `label` at `size` (before the interface size), or bring
/// it forward when it is open.
pub fn open_sized(
    app: &AppHandle,
    label: Label,
    lang: &'static Language,
    size: (f64, f64),
) -> Result<WebviewWindow, tauri::Error> {
    if let Some(w) = app.get_webview_window(&label.to_string()) {
        bring_forward(&w);
        return Ok(w);
    }
    let zoom = f64::from(ZOOM.load(std::sync::atomic::Ordering::Relaxed).clamp(50, 400)) / 100.0;
    let (width, height) = (size.0 * zoom, size.1 * zoom);
    let main = matches!(
        label,
        Label::Main | Label::Grabber | Label::Links | Label::PickLinks | Label::PickVideos | Label::Gallery
    );
    let builder = WebviewWindowBuilder::new(app, label.to_string(), WebviewUrl::App(label.page().into()))
        .title(label.title(lang))
        .inner_size(width, height)
        .resizable(main)
        .maximizable(main)
        .minimizable(main || matches!(label, Label::Download(_)))
        .on_navigation(stays_in_app)
        .devtools(cfg!(debug_assertions))
        .visible(true)
        .center();
    let builder = if main { builder.min_inner_size(520.0, 300.0) } else { builder };
    let builder = above_main(app, label, builder)?;
    let builder = page_below_title_bar(builder);
    // The drop target floats over other windows without a frame, and takes
    // links dropped on it as the page's own drops.
    let builder = if label == Label::DropTarget {
        builder.decorations(false).always_on_top(true).skip_taskbar(true).minimizable(false).disable_drag_drop_handler()
    } else {
        builder
    };
    builder.build()
}

/// Whether window `label` is a dialog that belongs over the main window:
/// not the main window or the other resizable ones, not a download's
/// progress window, which is minimized on its own, nor the drop target.
#[cfg(any(target_os = "linux", test))]
fn is_dialog(label: Label) -> bool {
    !matches!(
        label,
        Label::Main
            | Label::Grabber
            | Label::Links
            | Label::PickLinks
            | Label::PickVideos
            | Label::Gallery
            | Label::Download(_)
            | Label::DropTarget
    )
}

/// On Linux, a dialog opened while the main window is on screen is made the
/// main window's transient, so it stacks above it. GNOME and others give no
/// focus to a window that opens without the user's click, and put it under
/// the focused window, which hid Download File Info behind the main window.
/// Elsewhere the builder is unchanged.
#[cfg(target_os = "linux")]
fn above_main<'a>(
    app: &'a AppHandle,
    label: Label,
    builder: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> Result<WebviewWindowBuilder<'a, tauri::Wry, AppHandle>, tauri::Error> {
    let main = app.get_webview_window(&Label::Main.to_string());
    match main {
        Some(main)
            if is_dialog(label) && main.is_visible().unwrap_or(false) && !main.is_minimized().unwrap_or(false) =>
        {
            builder.parent(&main)
        }
        _ => Ok(builder),
    }
}

#[cfg(not(target_os = "linux"))]
fn above_main<'a>(
    _app: &'a AppHandle,
    _label: Label,
    builder: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> Result<WebviewWindowBuilder<'a, tauri::Wry, AppHandle>, tauri::Error> {
    Ok(builder)
}

/// On macOS, the page gets the whole inner size below the title bar. Tauri's
/// default title bar style there gives the window a full-size content view,
/// which counts the title bar in the inner size, so every window's page was
/// a title bar shorter than on Windows and Linux: fixed-size dialogs cut off
/// their last rows and Options scrolled. The transparent style keeps the
/// content view under the title bar. Elsewhere the builder is unchanged.
#[cfg(target_os = "macos")]
fn page_below_title_bar(
    builder: WebviewWindowBuilder<'_, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'_, tauri::Wry, AppHandle> {
    builder.title_bar_style(tauri::TitleBarStyle::Transparent)
}

#[cfg(not(target_os = "macos"))]
fn page_below_title_bar(
    builder: WebviewWindowBuilder<'_, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'_, tauri::Wry, AppHandle> {
    builder
}

/// Put `w`, just opened, in front of the other programs' windows. macOS
/// orders a new window only among its own program's windows while another
/// program is active, so one opened in the background stayed behind the
/// browser until UDM was clicked in the Dock. Focusing it makes UDM the
/// active program, and leaves its other windows where they are, minimized
/// or hidden. Elsewhere the system places a new window as it is built.
#[cfg(target_os = "macos")]
pub fn activate(w: &WebviewWindow) {
    if let Err(e) = w.set_focus() {
        tracing::warn!(window = w.label(), error = %e, "a window did not come to the front");
    }
}

#[cfg(not(target_os = "macos"))]
pub fn activate(_w: &WebviewWindow) {}

/// Restore `w` from the taskbar or the tray and give it the focus.
fn bring_forward(w: &WebviewWindow) {
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
}

/// Bring the window `label` forward if it is open, restoring it when it is
/// minimized, as double-clicking a download whose progress window is open
/// does. Returns whether it was open.
pub fn raise(app: &AppHandle, label: Label) -> bool {
    let window = app.get_webview_window(&label.to_string());
    if let Some(w) = &window {
        bring_forward(w);
    }
    window.is_some()
}

/// Show the main window from the tray, with the progress windows that were
/// minimized: a minimized progress window goes to the tray, as IDM's does,
/// and comes back with UDM. Wayland never tells a window it is minimized,
/// so on Linux every open progress window comes forward.
pub fn show_from_tray(app: &AppHandle, lang: &'static Language) {
    show_main(app, lang);
    for (label, w) in app.webview_windows() {
        let minimized = cfg!(target_os = "linux") || w.is_minimized().unwrap_or(false);
        if matches!(Label::parse(&label), Some(Label::Download(_))) && minimized {
            bring_forward(&w);
        }
    }
}

/// Whether a click on UDM's Dock icon brings the main window back, given the
/// windows on screen: when there are none. macOS brings forward the ones there
/// are, so a dialog or a download's window opened from the tray comes to the
/// front alone, as it opened. The drop target floats there all the time and
/// does not count.
#[cfg(any(target_os = "macos", test))]
fn dock_click_shows_main(on_screen: impl IntoIterator<Item = Label>) -> bool {
    on_screen.into_iter().all(|label| label == Label::DropTarget)
}

/// Answer a click on UDM's Dock icon, which macOS also sends when UDM is
/// opened again from Finder or Spotlight. Closing the main window hides it,
/// and macOS does not show a hidden window by itself. A minimized window is
/// not on screen either.
#[cfg(target_os = "macos")]
pub fn dock_clicked(app: &AppHandle, lang: &'static Language) {
    let on_screen = app
        .webview_windows()
        .into_iter()
        .filter(|(_, w)| w.is_visible().unwrap_or(false))
        .filter_map(|(label, _)| Label::parse(&label));
    if dock_click_shows_main(on_screen) {
        show_from_tray(app, lang);
    }
}

/// Close the window `label`, if it is open.
pub fn close(app: &AppHandle, label: Label) {
    if let Some(w) = app.get_webview_window(&label.to_string()) {
        let _ = w.destroy();
    }
}

/// Show the main window, opening it when it is not.
pub fn show_main(app: &AppHandle, lang: &'static Language) {
    if let Err(e) = open(app, Label::Main, lang) {
        tracing::warn!(error = %e, "the main window did not open");
    }
}

/// Set a window's title, such as a progress window's percentage.
pub fn set_title(app: &AppHandle, label: Label, title: &str) {
    if let Some(w) = app.get_webview_window(&label.to_string()) {
        // GTK sizes a window that cannot be resized to show its whole
        // title, so a long video name made the download window far wider.
        let title = if cfg!(target_os = "linux") { short_title(title) } else { title.into() };
        let _ = w.set_title(&title);
    }
}

/// The most characters of a title shown in a fixed-size window's title bar,
/// about what fits across the download window.
const TITLE_CHARS: usize = 56;

/// `title` cut to [`TITLE_CHARS`] characters, ending in an ellipsis when cut.
fn short_title(title: &str) -> std::borrow::Cow<'_, str> {
    match title.char_indices().nth(TITLE_CHARS) {
        Some((end, _)) => format!("{}…", title[..end].trim_end()).into(),
        None => title.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_titles_are_cut_to_fit_the_window() {
        assert_eq!(short_title("12% Clip.mp4"), "12% Clip.mp4");
        let name = "100% ঘরের উন্নতির জন্য সূরা বাকারা প্রতিদিন শুনুনI Surah Baqarah Full Quran Recitation.mp4";
        let short = short_title(name);
        assert!(short.starts_with("100% ঘরের"), "{short}");
        assert!(short.ends_with('…'), "{short}");
        assert_eq!(short.chars().count(), TITLE_CHARS + 1);
        assert_eq!(short_title(&"x".repeat(TITLE_CHARS)), "x".repeat(TITLE_CHARS));
    }

    #[test]
    fn labels_round_trip() {
        for label in [
            Label::Main,
            Label::AddUrl,
            Label::SaveAs(DownloadId::new(3)),
            Label::Download(DownloadId::new(4)),
            Label::Done(DownloadId::new(5)),
            Label::Remove,
            Label::About,
            Label::Options,
            Label::Scheduler,
            Label::Grabber,
            Label::Batch,
            Label::Links,
            Label::Properties(DownloadId::new(6)),
            Label::DropTarget,
            Label::Login,
            Label::Countdown,
            Label::Refresh,
            Label::Password,
            Label::PickLinks,
            Label::PickVideos,
            Label::Gallery,
            Label::ZipPreview,
            Label::Exception,
        ] {
            assert_eq!(Label::parse(&label.to_string()), Some(label));
        }
        assert_eq!(Label::parse("download-x"), None);
    }

    #[test]
    fn dialogs_stack_over_the_main_window() {
        assert!(is_dialog(Label::SaveAs(DownloadId::new(1))));
        assert!(is_dialog(Label::Options));
        assert!(is_dialog(Label::Done(DownloadId::new(1))));
        assert!(!is_dialog(Label::Main));
        assert!(!is_dialog(Label::Download(DownloadId::new(1))));
        assert!(!is_dialog(Label::DropTarget));
        assert!(!is_dialog(Label::Grabber));
    }

    #[test]
    fn a_caught_downloads_windows_come_forward() {
        use udm_application::daemon::Event;
        use udm_domain::queue::{Queue, MAIN_QUEUE};
        let mut s = AppState::default();
        let hear = |s: &mut AppState, event| {
            let at = std::time::Instant::now();
            crate::state::apply(s, crate::state::UiMessage::Daemon { event: Box::new(event), at, unix: 0 });
        };
        let id = DownloadId::new(1);
        let mut entry = crate::testing::entry(1, "a.zip", Status::Downloading, 100, 10);
        entry.from_browser = true;
        let list = |e: &udm_domain::download::DownloadEntry| Event::Downloads { items: vec![e.clone()] };
        hear(&mut s, list(&entry));
        for label in [Label::SaveAs(id), Label::Download(id), Label::PickLinks, Label::PickVideos, Label::Gallery] {
            assert!(comes_forward(&s, label), "{label}");
        }
        // These may open while the user types in another program.
        for label in [Label::Done(id), Label::DropTarget, Label::Login, Label::Download(DownloadId::new(9))] {
            assert!(!comes_forward(&s, label), "{label}");
        }
        // A queue starts its downloads by itself.
        let mut queue = Queue::new(MAIN_QUEUE, "Main queue");
        queue.order.push(id);
        hear(&mut s, Event::Queues { items: vec![queue] });
        assert!(!comes_forward(&s, Label::Download(id)));
        assert!(comes_forward(&s, Label::SaveAs(id)), "it still asks at once");
        // One added from a script or another program is not a caught one.
        hear(&mut s, Event::Queues { items: vec![] });
        entry.from_browser = false;
        hear(&mut s, list(&entry));
        assert!(!comes_forward(&s, Label::Download(id)));
    }

    #[test]
    fn windows_never_leave_the_app() {
        let ok = |u: &str| stays_in_app(&tauri::Url::parse(u).unwrap());
        assert!(ok("tauri://localhost/main.html"));
        assert!(ok("http://tauri.localhost/main.html"));
        assert!(!ok("https://example.com/"));
        assert!(!ok("file:///etc/passwd"));
    }

    #[test]
    fn a_dock_click_shows_the_main_window_when_no_other_is_on_screen() {
        let id = DownloadId::new(1);
        assert!(dock_click_shows_main([]));
        assert!(dock_click_shows_main([Label::DropTarget]), "it floats while UDM is in the tray");
        for label in [Label::Main, Label::SaveAs(id), Label::Download(id), Label::Done(id), Label::Options] {
            assert!(!dock_click_shows_main([label]), "{label}");
            assert!(!dock_click_shows_main([Label::DropTarget, label]), "{label}");
        }
    }
}
