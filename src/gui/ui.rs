//! Shared egui look and window logic for both apps.
//!
//! Both windows are built the same way: a header, numbered step cards (each with a file or folder and a
//! "Choose..." button), an optional warning banner, one big Convert button, a result card, and the
//! detailed log behind "Show details". The conversion runs on a background thread.
//!
//! GTA6SAVE_TEST (a JSON file) drives the window without a person, for the automated tests and the
//! README screenshots: scripted dialog answers, screenshots, and a report.

#![allow(dead_code)]

pub use eframe::egui::Color32;
use eframe::egui::{
    self, Align, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout, Margin, RichText, Stroke, Vec2,
};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------
// Colors
// ---------------------------------------------------------------------------------------------
pub const BG: Color32 = Color32::from_rgb(0x0E, 0x11, 0x16);
pub const CARD: Color32 = Color32::from_rgb(0x16, 0x1A, 0x22);
pub const CARD_LINE: Color32 = Color32::from_rgb(0x25, 0x2B, 0x37);
pub const DONE_LINE: Color32 = Color32::from_rgb(0x2D, 0x6A, 0x4D);
pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE9, 0xEF);
pub const TITLE: Color32 = Color32::from_rgb(0xF4, 0xF6, 0xFA);
pub const MUTED: Color32 = Color32::from_rgb(0x8B, 0x95, 0xA5);
pub const FIELD: Color32 = Color32::from_rgb(0x0F, 0x12, 0x18);
pub const ACCENT: Color32 = Color32::from_rgb(0x5B, 0x6C, 0xFF);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x6E, 0x7E, 0xFF);
pub const GREEN: Color32 = Color32::from_rgb(0x22, 0x89, 0x5A);
pub const OK_BG: Color32 = Color32::from_rgb(0x11, 0x24, 0x1B);
pub const OK_LINE: Color32 = Color32::from_rgb(0x1F, 0x6B, 0x47);
pub const OK_TEXT: Color32 = Color32::from_rgb(0x7C, 0xE3, 0xAE);
pub const ERR_BG: Color32 = Color32::from_rgb(0x2A, 0x15, 0x17);
pub const ERR_LINE: Color32 = Color32::from_rgb(0x7A, 0x2F, 0x36);
pub const ERR_TEXT: Color32 = Color32::from_rgb(0xFF, 0x9A, 0xA2);
pub const WARN_BG: Color32 = Color32::from_rgb(0x2A, 0x21, 0x12);
pub const WARN_LINE: Color32 = Color32::from_rgb(0x7A, 0x5A, 0x1A);
pub const WARN_TITLE: Color32 = Color32::from_rgb(0xFF, 0xCF, 0x70);
pub const WARN_TEXT: Color32 = Color32::from_rgb(0xE9, 0xC8, 0x8A);
pub const LINK: Color32 = Color32::from_rgb(0x8F, 0xB0, 0xFF);
pub const X_URL: &str = "https://x.com/BusiNoam";

/// Opens a web page in the default browser (the standard Windows way, with a fallback).
/// With GTA6SAVE_OPEN_LOG set (tests), the address is written to that file instead.
pub fn open_url(url: &str) {
    if let Some(log) = std::env::var_os("GTA6SAVE_OPEN_LOG") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(f, "{}", url);
        }
        return;
    }
    if !shell_open(url) {
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    }
}

#[cfg(windows)]
fn shell_open(url: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(hwnd: *mut core::ffi::c_void, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
    }
    let wide = |s: &str| std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let (op, file) = (wide("open"), wide(url));
    // SW_SHOWNORMAL = 1; a result above 32 means success
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), 1) > 32 }
}

#[cfg(not(windows))]
fn shell_open(_url: &str) -> bool {
    false
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

// ---------------------------------------------------------------------------------------------
// Settings (same JSON files as before, in %LOCALAPPDATA%\gta6-ps5-to-victory)
// ---------------------------------------------------------------------------------------------
pub struct Settings {
    path: PathBuf,
    pub map: serde_json::Map<String, serde_json::Value>,
}

impl Settings {
    pub fn load(name: &str) -> Self {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let path = base.join("gta6-ps5-to-victory").join(name);
        let map = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        Settings { path, map }
    }
    pub fn get(&self, k: &str) -> String {
        self.map.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
    }
    pub fn set(&mut self, k: &str, v: &str) {
        self.map.insert(k.to_string(), serde_json::Value::String(v.to_string()));
        if let Some(d) = self.path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&self.path, serde_json::to_vec(&self.map).unwrap_or_default());
    }
}

pub fn downloads() -> String {
    std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Downloads").to_string_lossy().to_string()).unwrap_or_default()
}

pub fn norm(p: &Path) -> String {
    p.to_string_lossy().replace('/', "\\")
}

pub fn dir_of(p: &str) -> String {
    Path::new(p).parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------
// Dialogs: real ones, or scripted answers in test mode
// ---------------------------------------------------------------------------------------------
#[derive(Default)]
pub struct TestScript {
    pub open: Vec<String>,
    pub folder: Vec<String>,
    pub save: Vec<String>,
    pub drop: Vec<String>,
    pub shots_dir: Option<String>,
    pub prefix: String,
    pub report: Option<String>,
    pub stay_open: bool,
    pub asked: Vec<String>,
    pub warnings: Vec<String>,
}

impl TestScript {
    fn from_env() -> Option<Self> {
        let p = std::env::var_os("GTA6SAVE_TEST")?;
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
        let list = |k: &str| -> Vec<String> {
            v.get(k).and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
        };
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(String::from);
        Some(TestScript {
            open: list("open"),
            folder: list("folder"),
            save: list("save"),
            drop: list("drop"),
            shots_dir: s("shots_dir"),
            prefix: s("prefix").unwrap_or_default(),
            report: s("report"),
            stay_open: v.get("stay_open").and_then(|x| x.as_bool()).unwrap_or(false),
            ..Default::default()
        })
    }
}

pub struct Dialogs {
    pub test: Option<TestScript>,
}

fn first_word(title: &str) -> String {
    title.split(':').next().unwrap_or(title).to_string()
}

impl Dialogs {
    pub fn open_zip(&mut self, title: &str, start: &str) -> Option<String> {
        if let Some(t) = &mut self.test {
            t.asked.push(first_word(title));
            return (!t.open.is_empty()).then(|| t.open.remove(0)).filter(|s| !s.is_empty()).map(|s| norm(Path::new(&s)));
        }
        let mut d = rfd::FileDialog::new().set_title(title).add_filter("Zip files", &["zip"]).add_filter("All files", &["*"]);
        if !start.is_empty() && Path::new(start).is_dir() {
            d = d.set_directory(start);
        }
        d.pick_file().map(|p| norm(&p))
    }
    pub fn folder(&mut self, title: &str, start: &str) -> Option<String> {
        if let Some(t) = &mut self.test {
            t.asked.push(format!("{} [folder, starts in {}]", first_word(title), Path::new(start).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or("-".into())));
            return (!t.folder.is_empty()).then(|| t.folder.remove(0)).filter(|s| !s.is_empty()).map(|s| norm(Path::new(&s)));
        }
        let mut d = rfd::FileDialog::new().set_title(title);
        if !start.is_empty() && Path::new(start).is_dir() {
            d = d.set_directory(start);
        }
        d.pick_folder().map(|p| norm(&p))
    }
    pub fn save_zip(&mut self, title: &str, start_dir: &str, file_name: &str) -> Option<String> {
        if let Some(t) = &mut self.test {
            t.asked.push(format!("{} [save as {}]", first_word(title), file_name));
            return (!t.save.is_empty()).then(|| t.save.remove(0)).filter(|s| !s.is_empty()).map(|s| norm(Path::new(&s)));
        }
        let mut d = rfd::FileDialog::new().set_title(title).add_filter("Zip files", &["zip"]).set_file_name(file_name);
        if !start_dir.is_empty() && Path::new(start_dir).is_dir() {
            d = d.set_directory(start_dir);
        }
        d.save_file().map(|p| {
            let s = norm(&p);
            if s.to_lowercase().ends_with(".zip") { s } else { format!("{}.zip", s) }
        })
    }
    pub fn warn(&mut self, title: &str, text: &str) {
        if let Some(t) = &mut self.test {
            t.warnings.push(text.lines().next().unwrap_or("").to_string());
            return;
        }
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title(title).set_description(text).set_buttons(rfd::MessageButtons::Ok).show();
    }
}

// ---------------------------------------------------------------------------------------------
// What each app supplies
// ---------------------------------------------------------------------------------------------
pub struct Look {
    pub window_title: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub chip: &'static str,
    pub banner: Option<(&'static str, &'static str)>,
    pub go_text: &'static str,
    pub steps: Vec<(&'static str, &'static str)>,
    /// 64x64 RGBA pixels for the window's title bar icon
    pub icon: &'static [u8],
}

/// A finished conversion: (zip, saves converted, skipped slots).
pub type Done = (PathBuf, usize, Vec<String>);
pub type Job = Box<dyn FnOnce(&mut dyn FnMut(&str)) -> gta6save::Result<Done> + Send>;

pub trait Converter {
    fn look(&self) -> Look;
    /// The text shown in each step's field ("" = not chosen yet).
    fn values(&self) -> Vec<String>;
    /// Opens the dialog for step `i`. True when something was chosen.
    fn choose(&mut self, i: usize, d: &mut Dialogs) -> bool;
    /// The questions asked when the window opens.
    fn first_run(&mut self, d: &mut Dialogs) -> bool;
    fn on_drop(&mut self, path: &str, d: &mut Dialogs);
    /// None when everything is chosen, otherwise what is missing.
    fn ready(&self) -> Option<String>;
    fn job(&self) -> Job;
    /// The result card's title and its "Next" lines (text, bold).
    fn success(&self, done: &Done) -> (String, Vec<(String, bool, Option<Color32>)>);
}

enum Msg {
    Log(String),
    Done(Result<Done, String>),
}

enum Outcome {
    Ok { title: String, path: String, next: Vec<(String, bool, Option<Color32>)> },
    Err(String),
}

enum Shot {
    Idle,
    Opened,
    Chosen,
    Running,
    Done,
    Finished,
}

pub struct Shell<C: Converter> {
    conv: C,
    dialogs: Dialogs,
    look: Look,
    frames: u64,
    first_run_done: bool,
    rx: Option<mpsc::Receiver<Msg>>,
    log: String,
    show_log: bool,
    outcome: Option<Outcome>,
    out_path: Option<PathBuf>,
    shot: Shot,
    shot_rx: Option<mpsc::Receiver<()>>,
}

impl<C: Converter> Shell<C> {
    pub fn new(conv: C) -> Self {
        let look = conv.look();
        let test = TestScript::from_env();
        let shot = if test.as_ref().and_then(|t| t.shots_dir.as_ref()).is_some() { Shot::Opened } else { Shot::Idle };
        Shell {
            conv,
            dialogs: Dialogs { test },
            look,
            frames: 0,
            first_run_done: false,
            rx: None,
            log: String::new(),
            show_log: false,
            outcome: None,
            out_path: None,
            shot,
            shot_rx: None,
        }
    }

    fn busy(&self) -> bool {
        self.rx.is_some()
    }

    fn start(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        if let Some(missing) = self.conv.ready() {
            self.dialogs.warn(self.look.window_title, &missing);
            return;
        }
        self.outcome = None;
        self.log.clear();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let job = self.conv.job();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let tx2 = tx.clone();
            let ctx2 = ctx.clone();
            let mut log = move |s: &str| {
                let _ = tx2.send(Msg::Log(s.to_string()));
                ctx2.request_repaint();
            };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut log)));
            let msg = match r {
                Ok(Ok(d)) => Ok(d),
                Ok(Err(e)) => Err(if e.is_user() { e.to_string() } else { format!("Something went wrong: {}", e) }),
                Err(_) => Err("Something went wrong (internal error).".to_string()),
            };
            let _ = tx.send(Msg::Done(msg));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };
        let mut finished = None;
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Log(s) => {
                    self.log.push_str(&s);
                    self.log.push('\n');
                }
                Msg::Done(r) => finished = Some(r),
            }
        }
        if let Some(r) = finished {
            self.rx = None;
            match r {
                Ok(d) => {
                    let (title, next) = self.conv.success(&d);
                    self.out_path = Some(d.0.clone());
                    self.outcome = Some(Outcome::Ok { title, path: norm(&d.0), next });
                }
                Err(e) => {
                    self.out_path = None;
                    self.outcome = Some(Outcome::Err(e));
                    self.show_log = true;
                }
            }
        }
    }

    fn open_folder(&self) {
        if let Some(p) = &self.out_path {
            let _ = std::process::Command::new("explorer").arg(format!("/select,{}", p.to_string_lossy())).spawn();
        }
    }

    fn write_report(&self) {
        let Some(t) = &self.dialogs.test else { return };
        let Some(report) = &t.report else { return };
        let (title, path) = match &self.outcome {
            Some(Outcome::Ok { title, path, .. }) => (title.clone(), path.clone()),
            Some(Outcome::Err(e)) => ("Couldn't convert".to_string(), e.clone()),
            None => (String::new(), String::new()),
        };
        let v = serde_json::json!({
            "asked": t.asked, "warnings": t.warnings, "result_title": title, "result_path": path,
            "zip_written": self.out_path.as_ref().map(|p| p.exists()).unwrap_or(false),
            "values": self.conv.values(), "log": self.log,
        });
        let _ = std::fs::write(report, serde_json::to_vec_pretty(&v).unwrap_or_default());
    }

    fn screenshot(&mut self, ctx: &egui::Context, name: &str) {
        let Some(dir) = self.dialogs.test.as_ref().and_then(|t| t.shots_dir.clone()) else { return };
        let file = PathBuf::from(dir).join(format!("{}{}", self.dialogs.test.as_ref().unwrap().prefix, name));
        let (tx, rx) = mpsc::channel();
        self.shot_rx = Some(rx);
        let ctx2 = ctx.clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
            let _ = save_png(&file, &img);
            let _ = tx.send(());
            ctx2.request_repaint();
        })));
    }

    /// Test mode: the scripted steps, one per frame once the window has settled.
    fn drive_test(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.shot_rx {
            if rx.try_recv().is_err() {
                ctx.request_repaint();
                return;
            }
            self.shot_rx = None;
        }
        ctx.request_repaint();
        if self.frames < 8 {
            return;
        }
        if self.dialogs.test.as_ref().map(|t| t.stay_open).unwrap_or(false) {
            return; // test: just show the window (for real mouse clicks)
        }
        match self.shot {
            Shot::Idle => {
                if !self.first_run_done {
                    self.first_run_done = true;
                    let drops = self.dialogs.test.as_mut().map(|t| std::mem::take(&mut t.drop)).unwrap_or_default();
                    if !drops.is_empty() {
                        for d in drops {
                            self.conv.on_drop(&norm(Path::new(&d)), &mut self.dialogs);
                        }
                        self.write_report();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        return;
                    }
                    if self.conv.first_run(&mut self.dialogs) {
                        self.start(ctx);
                    }
                }
                if !self.busy() && self.frames > 10 {
                    self.write_report();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Shot::Opened => {
                self.first_run_done = true;
                self.screenshot(ctx, "1-app-opened.png");
                self.shot = Shot::Chosen;
            }
            Shot::Chosen => {
                for i in 0..self.look.steps.len() {
                    if self.conv.values()[i].is_empty() || i > 0 {
                        self.conv.choose(i, &mut self.dialogs);
                    }
                }
                self.shot = Shot::Running;
            }
            Shot::Running => {
                self.screenshot(ctx, "2-files-chosen.png");
                self.start(ctx);
                self.shot = Shot::Done;
            }
            Shot::Done => {
                if !self.busy() && self.outcome.is_some() {
                    self.show_log = true;
                    self.shot = Shot::Finished;
                }
            }
            Shot::Finished => {
                if self.frames % 3 == 0 {
                    self.screenshot(ctx, "3-done.png");
                    self.write_report();
                    self.shot = Shot::Idle;
                    self.first_run_done = true;
                    // close after the screenshot is saved
                    self.frames = 0;
                }
            }
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.frames += 1;
        self.poll();
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        // drag and drop
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| egui::DroppedFile::path(f.as_ref()).to_path_buf()).collect());
        if let Some(p) = dropped.first() {
            if !self.busy() {
                self.conv.on_drop(&norm(p), &mut self.dialogs);
            }
        }

        if self.dialogs.test.is_some() {
            self.drive_test(&ctx);
        } else if !self.first_run_done && self.frames >= 3 {
            self.first_run_done = true;
            if self.conv.first_run(&mut self.dialogs) {
                self.start(&ctx);
            }
        }

        // footer: "Made by Noamb15", always visible at the bottom; opens Noamb15's X account
        egui::Panel::bottom("made-by")
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(Color32::from_rgb(0x0B, 0x0E, 0x13)).inner_margin(Margin::symmetric(16, 8)))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let id = ui.make_persistent_id("made-by-link");
                    let hovered = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
                    let mut text = RichText::new("Made by Noamb15  ·  @BusiNoam on X").size(12.5).color(if hovered { LINK } else { Color32::from_rgb(0x8A, 0x9A, 0xC8) });
                    if hovered {
                        text = text.underline();
                    }
                    let r = ui
                        .add(egui::Button::new(text).frame(false))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Open @BusiNoam on X");
                    let now = r.hovered();
                    if now != hovered {
                        ui.ctx().data_mut(|d| d.insert_temp(id, now));
                        ui.ctx().request_repaint();
                    }
                    if r.clicked() {
                        open_url(X_URL);
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(26, 20)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.content(ui, &ctx));
            });
    }

    fn content(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
        // header
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(self.look.title).font(semibold(27.0)).color(TITLE));
                ui.label(RichText::new(self.look.subtitle).size(14.0).color(Color32::from_rgb(0x98, 0xA2, 0xB3)));
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x1C, 0x22, 0x30))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x2A, 0x35, 0x50)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(10, 3))
                    .show(ui, |ui| ui.label(RichText::new(self.look.chip).font(semibold(12.0)).color(Color32::from_rgb(0x9D, 0xB4, 0xFF))));
            });
        });
        ui.add_space(4.0);

        if let Some((t, x)) = self.look.banner {
            egui::Frame::new()
                .fill(WARN_BG)
                .stroke(Stroke::new(1.0, WARN_LINE))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(RichText::new(t).font(semibold(14.5)).color(WARN_TITLE));
                    ui.label(RichText::new(x).size(13.0).color(WARN_TEXT));
                });
        }

        // steps
        let values = self.conv.values();
        let steps = self.look.steps.clone();
        for (i, (title, hint)) in steps.iter().enumerate() {
            let value = values.get(i).cloned().unwrap_or_default();
            let done = !value.is_empty();
            let mut clicked = false;
            egui::Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, if done { DONE_LINE } else { CARD_LINE }))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(16, 14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_top(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 15.0, if done { GREEN } else { Color32::from_rgb(0x23, 0x2A, 0x36) });
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            if done { "✓".to_string() } else { (i + 1).to_string() },
                            FontId::proportional(15.0),
                            if done { Color32::WHITE } else { Color32::from_rgb(0xC8, 0xD0, 0xDC) },
                        );
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.label(RichText::new(*title).font(semibold(15.5)).color(Color32::from_rgb(0xF1, 0xF3, 0xF7)));
                            ui.add(egui::Label::new(RichText::new(*hint).size(13.0).color(MUTED)).wrap());
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                let bw = 96.0;
                                let w = ui.available_width() - bw - 8.0;
                                let mut shown = if done { value.clone() } else { "Not chosen yet".to_string() };
                                egui::Frame::new()
                                    .fill(FIELD)
                                    .stroke(Stroke::new(1.0, CARD_LINE))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 7))
                                    .show(ui, |ui| {
                                        ui.set_width(w - 20.0);
                                        ui.add(
                                            egui::TextEdit::singleline(&mut shown)
                                                .interactive(false)
                                                .frame(egui::Frame::NONE)
                                                .desired_width(w - 20.0)
                                                .text_color(if done { Color32::from_rgb(0xC9, 0xD1, 0xDD) } else { Color32::from_rgb(0x5F, 0x68, 0x78) }),
                                        )
                                        .on_hover_text(&value);
                                    });
                                let b = egui::Button::new(RichText::new("Choose...").size(13.5).color(TEXT))
                                    .fill(Color32::from_rgb(0x22, 0x29, 0x36))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x2E, 0x36, 0x46)))
                                    .corner_radius(CornerRadius::same(8))
                                    .min_size(Vec2::new(bw, 34.0));
                                if ui.add_enabled(!self.busy(), b).clicked() {
                                    clicked = true;
                                }
                            });
                        });
                    });
                });
            if clicked {
                self.conv.choose(i, &mut self.dialogs);
            }
        }

        // convert
        ui.add_space(2.0);
        let label = if self.busy() { "Converting..." } else { self.look.go_text };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), egui::Sense::click());
        let fill = if self.busy() {
            Color32::from_rgb(0x25, 0x2C, 0x3A)
        } else if resp.is_pointer_button_down_on() {
            Color32::from_rgb(0x4A, 0x58, 0xE0)
        } else if resp.hovered() {
            ACCENT_HOVER
        } else {
            ACCENT
        };
        ui.painter().rect_filled(rect, CornerRadius::same(11), fill);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, semibold(16.5), if self.busy() { MUTED } else { Color32::WHITE });
        let resp = resp.on_hover_cursor(if self.busy() { egui::CursorIcon::Default } else { egui::CursorIcon::PointingHand });
        if resp.clicked() && !self.busy() {
            self.start(ctx);
        }
        if self.busy() {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(16.0).color(ACCENT));
                ui.label(RichText::new("Converting, please wait...").color(MUTED));
            });
        }

        // result
        let mut open = false;
        if let Some(o) = &self.outcome {
            let (bg, line) = match o {
                Outcome::Ok { .. } => (OK_BG, OK_LINE),
                Outcome::Err(_) => (ERR_BG, ERR_LINE),
            };
            egui::Frame::new().fill(bg).stroke(Stroke::new(1.0, line)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(18, 14)).show(
                ui,
                |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 6.0;
                    match o {
                        Outcome::Ok { title, path, next } => {
                            ui.label(RichText::new(title).font(semibold(17.5)).color(OK_TEXT));
                            ui.add(egui::Label::new(RichText::new(path).size(13.5).color(Color32::from_rgb(0xD7, 0xDD, 0xE7))).wrap().selectable(true));
                            for (t, strong, color) in next {
                                let mut r = RichText::new(t).size(13.5).color(color.unwrap_or(Color32::from_rgb(0xA9, 0xB3, 0xC2)));
                                if *strong {
                                    r = r.font(semibold(13.5)).color(color.unwrap_or(Color32::from_rgb(0xD7, 0xDD, 0xE7)));
                                }
                                ui.add(egui::Label::new(r).wrap());
                            }
                            let b = egui::Button::new(RichText::new("Open folder").size(13.5).color(TEXT))
                                .fill(Color32::from_rgb(0x22, 0x29, 0x36))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(0x2E, 0x36, 0x46)))
                                .corner_radius(CornerRadius::same(8))
                                .min_size(Vec2::new(110.0, 34.0));
                            if ui.add(b).clicked() {
                                open = true;
                            }
                        }
                        Outcome::Err(e) => {
                            ui.label(RichText::new("Couldn't convert").font(semibold(17.5)).color(ERR_TEXT));
                            ui.add(egui::Label::new(RichText::new(e).size(13.5).color(Color32::from_rgb(0xE8, 0xD0, 0xD3))).wrap().selectable(true));
                        }
                    }
                },
            );
        }
        if open {
            self.open_folder();
        }

        // details
        let toggle = if self.show_log { "Hide details ▴" } else { "Show details ▾" };
        if ui.add(egui::Label::new(RichText::new(toggle).size(13.5).color(LINK)).sense(egui::Sense::click())).clicked() {
            self.show_log = !self.show_log;
        }
        if self.show_log {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x0B, 0x0E, 0x13))
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x28, 0x33)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical().id_salt("log").max_height(260.0).stick_to_bottom(true).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(RichText::new(&self.log).monospace().size(12.5).color(Color32::from_rgb(0xB8, 0xC1, 0xCF))).wrap());
                    });
                });
        }
    }
}

impl<C: Converter> eframe::App for Shell<C> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

/// Opens the window (or, with arguments, runs headless; see each app's main).
pub fn run<C: Converter + 'static>(conv: C) -> eframe::Result {
    let look = conv.look();
    let title = look.window_title;
    eframe::run_native(
        title,
        options(title, look.icon),
        Box::new(move |cc| {
            setup(&cc.egui_ctx);
            Ok(Box::new(Shell::new(conv)))
        }),
    )
}

// ---------------------------------------------------------------------------------------------
// Setup: fonts and colors
// ---------------------------------------------------------------------------------------------
pub fn setup(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\Windows"));
    let mut add = |name: &str, file: &str, family: FontFamily, first: bool| {
        if let Ok(bytes) = std::fs::read(windir.join("Fonts").join(file)) {
            fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            let fam = fonts.families.entry(family).or_default();
            if first {
                fam.insert(0, name.to_string());
            } else {
                fam.push(name.to_string());
            }
        }
    };
    add("segoe", "segoeui.ttf", FontFamily::Proportional, true);
    add("segoe-semibold", "seguisb.ttf", FontFamily::Name("semibold".into()), false);
    add("segoe-symbol", "seguisym.ttf", FontFamily::Proportional, false);
    add("cascadia", "CascadiaMono.ttf", FontFamily::Monospace, true);
    add("segoe-symbol-mono", "seguisym.ttf", FontFamily::Monospace, false);
    {
        // the "semibold" family: Segoe UI Semibold, then the normal fonts as fallback (✓, ⚠, ➜ ...)
        let regular = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        let fam = fonts.families.entry(FontFamily::Name("semibold".into())).or_default();
        for f in regular {
            if !fam.contains(&f) {
                fam.push(f);
            }
        }
    }
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = FIELD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(0x3B, 0x6F, 0xF5);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x22, 0x29, 0x36);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2A, 0x32, 0x42);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0x1D, 0x23, 0x2E);
    ctx.set_visuals(v);
}

/// Native window options shared by both apps.
pub fn options(title: &str, icon: &[u8]) -> eframe::NativeOptions {
    // tests that take the README screenshots use a tall window so everything fits in one picture
    let tall = TestScript::from_env().map(|t| t.shots_dir.is_some()).unwrap_or(false);
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(if tall { [860.0, 1300.0] } else { [840.0, 760.0] })
            .with_min_inner_size([720.0, 520.0])
            .with_drag_and_drop(true)
            .with_icon(egui::IconData { rgba: icon.to_vec(), width: 64, height: 64 }),
        ..Default::default()
    }
}

/// Writes a screenshot as PNG (8-bit RGB).
fn save_png(path: &Path, img: &egui::ColorImage) -> std::io::Result<()> {
    use std::io::Write;
    let (w, h) = (img.size[0], img.size[1]);
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let c = img.pixels[y * w + x];
            raw.extend_from_slice(&[c.r(), c.g(), c.b()]);
        }
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(&raw)?;
    let idat = z.finish()?;
    let chunk = |out: &mut Vec<u8>, t: &[u8], d: &[u8]| {
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        out.extend_from_slice(t);
        out.extend_from_slice(d);
        let mut crc = flate2::Crc::new();
        crc.update(t);
        crc.update(d);
        out.extend_from_slice(&crc.sum().to_be_bytes());
    };
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &ihdr);
    chunk(&mut png, b"IDAT", &idat);
    chunk(&mut png, b"IEND", &[]);
    std::fs::write(path, png)
}

/// Headless mode for the command line: writes the log next to the output (a windowed .exe has no console).
pub fn headless(log_name: &str, dest: &str, job: Job) -> i32 {
    let mut lines: Vec<String> = Vec::new();
    let r = {
        let mut log = |s: &str| lines.push(s.to_string());
        job(&mut log)
    };
    let dest_dir = if dest.to_lowercase().ends_with(".zip") { dir_of(dest) } else { dest.to_string() };
    let (dir, code) = match r {
        Ok((out, _, _)) => (out.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(), 0),
        Err(e) => {
            lines.push(format!("ERROR: {}", e));
            (dest_dir, if e.is_user() { 1 } else { 2 })
        }
    };
    let dir = if dir.is_empty() { ".".to_string() } else { dir };
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(Path::new(&dir).join(log_name), lines.join("\n") + "\n");
    code
}
