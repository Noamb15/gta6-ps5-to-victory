//! Victory-save-to-PS5.exe: the window for the Victory -> PS5 conversion.
//!
//!   1. Victory saves: this PC's are found by themselves (or choose a zip from F1 > EXPORT SAVE)
//!   2. your decrypted PS5 save zip (from Garlic Save Manager), used as the template
//!   3. where to save (a normal "Save as" window)
//! Tested on a real PS5 (autosave and story slots, imported with Garlic Save Manager's IMPORT).
//! Command line (no window): Victory-save-to-PS5.exe <PS5 save zip> <victory zip/folder or -> <folder or output zip>

#![windows_subsystem = "windows"]

#[path = "../gui/ui.rs"]
mod ui;

use gta6save::{victory, victory_to_ps5};
use std::path::{Path, PathBuf};
use ui::{Color32, Converter, Dialogs, Done, Job, Look, Settings, Theme};

const APP_NAME: &str = "GTA VI - Victory save to PS5";

struct VictoryToPs5 {
    source: Option<String>, // None = this PC's Victory saves
    source_text: String,
    ps5: String,
    out: String,
    settings: Settings,
}

impl VictoryToPs5 {
    fn use_source(&mut self, path: &str, d: &mut Dialogs) -> bool {
        if victory_to_ps5::zip_kind(Path::new(path)) == Some("ps5") {
            d.warn(
                APP_NAME,
                "That zip is your PS5 save, not a Victory save.\n\nFor step 1, choose a zip made by F1 › EXPORT SAVE in the game\n(they are in the Saves folder next to your game).",
            );
            return false;
        }
        self.source = Some(path.to_string());
        self.source_text = path.to_string();
        self.settings.set("source_dir", &ui::dir_of(path));
        true
    }

    fn use_ps5(&mut self, path: &str, d: &mut Dialogs) -> bool {
        if victory_to_ps5::zip_kind(Path::new(path)) == Some("victory") {
            d.warn(
                APP_NAME,
                "That zip is a Victory save (made by F1 › EXPORT SAVE), not your PS5 save.\n\nFor step 2, choose the zip you got from Garlic Save Manager\n(for example PPSA38500_saves_dec.zip, usually in your Downloads).",
            );
            return false;
        }
        self.ps5 = path.to_string();
        self.settings.set("ps5_dir", &ui::dir_of(path));
        true
    }

    fn pick_source(&mut self, d: &mut Dialogs) -> bool {
        loop {
            let start = match self.settings.get("source_dir") {
                s if !s.is_empty() => s,
                _ if Path::new("C:\\Games").is_dir() => "C:\\Games".to_string(),
                _ => String::new(),
            };
            let Some(p) = d.open_zip("Step 1 of 3: choose a Victory save zip (made by the in-game F1 menu › EXPORT SAVE)", &start) else {
                return false;
            };
            if self.use_source(&p, d) {
                return true;
            }
        }
    }

    fn pick_ps5(&mut self, d: &mut Dialogs) -> bool {
        loop {
            let start = match self.settings.get("ps5_dir") {
                s if !s.is_empty() => s,
                _ => ui::downloads(),
            };
            let Some(p) = d.open_zip("Step 2 of 3: choose your DECRYPTED PS5 save zip (from Garlic Save Manager)", &start) else {
                return false;
            };
            if self.use_ps5(&p, d) {
                return true;
            }
        }
    }

    fn pick_dest(&mut self, d: &mut Dialogs) -> bool {
        let start = if !self.out.is_empty() {
            ui::dir_of(&self.out)
        } else {
            match self.settings.get("dest_dir") {
                s if !s.is_empty() => s,
                _ => ui::downloads(),
            }
        };
        let Some(p) = d.save_zip("Step 3 of 3: save the new PS5 save as...", &start, victory_to_ps5::OUT_NAME) else {
            return false;
        };
        self.settings.set("dest_dir", &ui::dir_of(&p));
        self.out = p;
        true
    }
}

impl Converter for VictoryToPs5 {
    fn look(&self) -> Look {
        Look {
            window_title: APP_NAME,
            title: "Take your Victory save back to PS5",
            subtitle: "Puts your Victory GTA VI story saves into your own PS5 save, ready for Garlic's IMPORT.",
            chip: "VICTORY ➜ PS5",
            banner: Some((
                "✓  TESTED ON A REAL PS5",
                "Saves made by this app loaded and played on a real PS5 (the autosave and the story slots). Still keep a backup of your original PS5 save.",
                false,
            )),
            go_text: "Convert to PS5",
            steps: vec![
                ("Your Victory saves", "Found on this PC by themselves. To use a zip made by F1 › EXPORT SAVE instead, use the Choose button."),
                (
                    "Your decrypted PS5 save",
                    "A fresh PPSA38500_saves_dec.zip from YOUR PS5: Garlic Save Manager › BROWSE › ⋮ next to GTA VI › Export All Decrypted. It holds your PS5 account's files. Your PS5 needs a save in each slot you bring back.",
                ),
                ("Save as", "Where to save the zip for Garlic's IMPORT. It holds only the save folders to import."),
            ],
            icon: include_bytes!("../../assets/victory-to-ps5.rgba"),
            theme: Theme {
                background: include_bytes!("../../assets/night-bg.png"),
                header: include_bytes!("../../assets/night-header.png"),
                card: Color32::from_rgba_unmultiplied(8, 10, 36, 215),
                card_line: Color32::from_rgba_unmultiplied(43, 216, 255, 100),
                done_line: Color32::from_rgb(0xFF, 0x4F, 0xA3),
                badge: Color32::from_rgb(0x1C, 0x8F, 0xD8),
                done_badge: Color32::from_rgb(0xD6, 0x2D, 0x8C),
                field: Color32::from_rgba_unmultiplied(2, 4, 16, 190),
                field_line: Color32::from_rgba_unmultiplied(43, 216, 255, 60),
                button: Color32::from_rgba_unmultiplied(43, 216, 255, 45),
                button_line: Color32::from_rgb(0x2B, 0xD8, 0xFF),
                go: (Color32::from_rgb(0x2B, 0xD8, 0xFF), Color32::from_rgb(0xB0, 0x4C, 0xE0)),
                chip: (Color32::from_rgba_unmultiplied(43, 216, 255, 50), Color32::from_rgb(0x2B, 0xD8, 0xFF), Color32::from_rgb(0xD6, 0xF6, 0xFF)),
                subtitle: Color32::from_rgb(0xD6, 0xF6, 0xFF),
                hint: Color32::from_rgb(0xB4, 0xC2, 0xEA),
                link: Color32::from_rgb(0x7C, 0xE8, 0xFF),
                footer: Color32::from_rgba_unmultiplied(3, 4, 16, 215),
            },
        }
    }
    fn values(&self) -> Vec<String> {
        vec![self.source_text.clone(), self.ps5.clone(), self.out.clone()]
    }
    fn choose(&mut self, i: usize, d: &mut Dialogs) -> bool {
        match i {
            0 => self.pick_source(d),
            1 => self.pick_ps5(d),
            _ => self.pick_dest(d),
        }
    }
    fn first_run(&mut self, d: &mut Dialogs) -> bool {
        if self.source_text.is_empty() && !self.pick_source(d) {
            return false;
        }
        (!self.ps5.is_empty() || self.pick_ps5(d)) && self.pick_dest(d)
    }
    fn on_drop(&mut self, path: &str, d: &mut Dialogs) {
        match victory_to_ps5::zip_kind(Path::new(path)) {
            Some("victory") => {
                self.use_source(path, d);
            }
            Some("ps5") => {
                self.use_ps5(path, d);
            }
            _ => d.warn(APP_NAME, "That doesn't look like a Victory save or a decrypted PS5 save."),
        }
    }
    fn ready(&self) -> Option<String> {
        if self.source_text.is_empty() {
            return Some("No Victory saves on this PC: choose a zip made by F1 › EXPORT SAVE (step 1).".into());
        }
        if self.ps5.is_empty() {
            return Some("Choose your decrypted PS5 save zip (step 2).".into());
        }
        if self.out.is_empty() {
            return Some("Choose where to save the new zip (step 3).".into());
        }
        None
    }
    fn job(&self) -> Job {
        let (ps5, source, out) = (PathBuf::from(&self.ps5), self.source.clone().map(PathBuf::from), PathBuf::from(&self.out));
        Box::new(move |log| victory_to_ps5::run(&ps5, source.as_deref(), &out, log).map(|o| (o.zip, o.converted, o.skipped)))
    }
    fn success(&self, done: &Done) -> (String, Vec<(String, bool, Option<ui::Color32>)>) {
        let n = done.1;
        let mut next = vec![
            (
                format!(
                    "Next: unzip it and open the folder inside (PPSA38500). Select all {} folder{} in it (Ctrl+A) and drag them together onto Garlic Save Manager's IMPORT page.",
                    n,
                    if n == 1 { "" } else { "s" }
                ),
                true,
                None,
            ),
            ("Don't drag the PPSA38500 folder itself. \"HOW TO IMPORT INTO GARLIC.txt\" in the zip says which save each folder is. Keep a copy of your original PS5 save.".to_string(), false, None),
        ];
        if !done.2.is_empty() {
            next.push((format!("Skipped (see details): {}", done.2.join(", ")), true, None));
        }
        (format!("✓  {} save{} converted", n, if n == 1 { "" } else { "s" }), next)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 3 {
        let ps5 = PathBuf::from(&args[0]);
        let source = (args[1] != "-").then(|| PathBuf::from(&args[1]));
        let out = PathBuf::from(&args[2]);
        let job: Job = Box::new(move |log| victory_to_ps5::run(&ps5, source.as_deref(), &out, log).map(|o| (o.zip, o.converted, o.skipped)));
        std::process::exit(ui::headless("victory-to-ps5.log", &args[2], job));
    }
    let settings = Settings::load("settings-to-ps5.json");
    // show Victory's own saves folder (…\victory\data\7952987A\saves), wherever Victory keeps it
    let source_text = victory::victory_save_folder()
        .and_then(|f| f.parent().and_then(|p| p.parent()).map(ui::norm))
        .unwrap_or_default();
    let mut app = VictoryToPs5 { source: None, source_text, ps5: String::new(), out: String::new(), settings };
    if let Some(p) = args.first().filter(|p| Path::new(p).is_file()) {
        // a zip was dropped onto the .exe
        match victory_to_ps5::zip_kind(Path::new(p)) {
            Some("victory") => {
                app.source = Some(ui::norm(Path::new(p)));
                app.source_text = ui::norm(Path::new(p));
            }
            Some("ps5") => app.ps5 = ui::norm(Path::new(p)),
            _ => {}
        }
    }
    let _ = ui::run(app);
}
