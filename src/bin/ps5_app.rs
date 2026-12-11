//! PS5-save-to-Victory.exe: the window for the PS5 -> Victory conversion.
//!
//! When it opens it asks for:
//!   1. your decrypted PS5 save zip (from Garlic Save Manager)
//!   2. where to save the import zip (your game's Saves folder, next to game_scarlett_master.exe)
//! A choice above the steps picks the emulator: Victory (F1 > IMPORT SAVE), Mandy (Leonida launcher's
//! Saves > Restore), VODKA or LarpCity (the saves go straight into their save folder, after a backup). All use
//! the same save files; only how they get in differs.
//! You can also drop a zip on the window (or on the .exe).
//! Command line (no window): PS5-save-to-Victory.exe <ps5 save> <folder or output zip>

#![windows_subsystem = "windows"]

#[path = "../gui/ui.rs"]
mod ui;

use gta6save::victory::Emu;
use gta6save::{ps5_to_victory, victory_to_ps5};
use std::path::{Path, PathBuf};
use ui::{Color32, Converter, Dialogs, Done, Job, Look, Settings, Theme};

const APP_NAME: &str = "GTA VI - PS5 save to Victory";

struct Ps5ToVictory {
    ps5: String,
    dest: String,
    emu: Emu,
    settings: Settings,
}

/// The setting that keeps the last "save it in" folder, one per emulator.
fn dest_key(emu: Emu) -> &'static str {
    match emu {
        Emu::Victory => "dest",
        Emu::Mandy => "dest_mandy",
        Emu::Vodka => "dest_vodka",
        Emu::LarpCity => "dest_larpcity",
    }
}

/// A direct emulator's (VODKA's, LarpCity's) data folder on this PC (the one with 7952987A in it), or "".
fn direct_data(emu: Emu) -> String {
    emu.data_dirs()
        .into_iter()
        .find(|d| d.join(gta6save::victory::TITLE_ID).is_dir())
        .map(|d| ui::norm(&d))
        .unwrap_or_default()
}

/// The remembered "save it in" folder for this emulator (for VODKA and LarpCity: their data folder, found by
/// itself).
fn dest_for(settings: &Settings, emu: Emu) -> String {
    let d = settings.get(dest_key(emu));
    if d.is_empty() && emu.is_direct() { direct_data(emu) } else { d }
}

impl Ps5ToVictory {
    fn use_ps5(&mut self, path: &str, d: &mut Dialogs) -> bool {
        if victory_to_ps5::zip_kind(Path::new(path)) == Some("victory") {
            d.warn(
                APP_NAME,
                "That zip is a Victory save (made by F1 › EXPORT SAVE), not your PS5 save.\n\nChoose the zip you got from Garlic Save Manager\n(for example PPSA38500_saves_dec.zip, usually in your Downloads).",
            );
            return false;
        }
        self.ps5 = path.to_string();
        self.settings.set("ps5_dir", &ui::dir_of(path));
        true
    }

    fn pick_ps5(&mut self, d: &mut Dialogs) -> bool {
        loop {
            let start = match self.settings.get("ps5_dir") {
                s if !s.is_empty() => s,
                _ => ui::downloads(),
            };
            let Some(p) = d.open_zip("Step 1 of 2: choose your DECRYPTED PS5 save zip (from Garlic Save Manager)", &start) else {
                return false;
            };
            if self.use_ps5(&p, d) {
                return true;
            }
        }
    }

    fn pick_dest(&mut self, d: &mut Dialogs) -> bool {
        let start = if !self.dest.is_empty() {
            self.dest.clone()
        } else if self.emu == Emu::Mandy {
            ui::downloads()
        } else if self.emu.is_direct() {
            direct_data(self.emu)
        } else if Path::new("C:\\Games").is_dir() {
            "C:\\Games".to_string()
        } else {
            String::new()
        };
        let title = match self.emu {
            Emu::Mandy => "Step 2 of 2: where to save the zip for Mandy? (any folder, e.g. Downloads)",
            Emu::Vodka => "Step 2 of 2: choose VODKA's data folder (usually %APPDATA%\\app.skuza.vodka\\data)",
            Emu::LarpCity => "Step 2 of 2: choose LarpCity's data folder (the data folder in your Larp folder, next to series-s.cmd)",
            Emu::Victory => "Step 2 of 2: where to save? Choose your game's Saves folder (next to game_scarlett_master.exe)",
        };
        let Some(mut p) = d.folder(title, &start) else {
            return false;
        };
        if self.emu == Emu::Victory && Path::new(&p).join("game_scarlett_master.exe").is_file() {
            p = ui::norm(&Path::new(&p).join("Saves")); // the game folder was chosen: use its Saves folder
        }
        self.dest = p.clone();
        self.settings.set(dest_key(self.emu), &p);
        true
    }
}

impl Converter for Ps5ToVictory {
    fn look(&self) -> Look {
        Look {
            window_title: APP_NAME,
            title: "Play your PS5 save in Victory, Mandy, VODKA or LarpCity",
            subtitle: "Turns your decrypted PS5 GTA VI save into saves for Victory, Mandy (Leonida launcher), VODKA or LarpCity.",
            chip: "PS5 ➜ 4 PC EMULATORS",
            banner: None,
            go_text: "Convert",
            steps: vec![
                (
                    "Your decrypted PS5 save",
                    "PPSA38500_saves_dec.zip, from Garlic Save Manager: BROWSE › ⋮ next to GTA VI › Export All Decrypted. No need to unzip it. You can also drop it on this window.",
                ),
                (
                    "Save it in",
                    "Victory: your game's Saves folder, next to game_scarlett_master.exe (the game folder works too). Mandy: any folder. VODKA / LarpCity: its data folder.",
                ),
            ],
            options: vec![(
                "Play it on",
                "All use the same save files. Only how they get in differs.",
                vec!["Victory (F1 › IMPORT SAVE)", "Mandy (Saves › Restore)", "VODKA (straight in)", "LarpCity (straight in)"],
            )],
            icon: include_bytes!("../../assets/ps5-to-victory.rgba"),
            theme: Theme {
                background: include_bytes!("../../assets/sunset-bg.png"),
                header: include_bytes!("../../assets/sunset-header.png"),
                card: Color32::from_rgba_unmultiplied(24, 8, 44, 215),
                card_line: Color32::from_rgba_unmultiplied(255, 79, 163, 110),
                done_line: Color32::from_rgb(0x19, 0xE6, 0xC1),
                badge: Color32::from_rgb(0xFF, 0x2D, 0x9B),
                done_badge: Color32::from_rgb(0x12, 0xB8, 0x9B),
                field: Color32::from_rgba_unmultiplied(8, 2, 18, 190),
                field_line: Color32::from_rgba_unmultiplied(255, 140, 200, 60),
                button: Color32::from_rgba_unmultiplied(255, 79, 163, 60),
                button_line: Color32::from_rgb(0xFF, 0x4F, 0xA3),
                go: (Color32::from_rgb(0xFF, 0x4F, 0xA3), Color32::from_rgb(0xFF, 0x92, 0x48)),
                chip: (Color32::from_rgba_unmultiplied(255, 45, 155, 70), Color32::from_rgb(0xFF, 0x4F, 0xA3), Color32::from_rgb(0xFF, 0xE3, 0xF1)),
                subtitle: Color32::from_rgb(0xFF, 0xE3, 0xF1),
                hint: Color32::from_rgb(0xE3, 0xC2, 0xEE),
                link: Color32::from_rgb(0xFF, 0xB3, 0xDC),
                footer: Color32::from_rgba_unmultiplied(14, 3, 26, 215),
            },
        }
    }
    fn values(&self) -> Vec<String> {
        vec![self.ps5.clone(), self.dest.clone()]
    }
    fn choose(&mut self, i: usize, d: &mut Dialogs) -> bool {
        if i == 0 { self.pick_ps5(d) } else { self.pick_dest(d) }
    }
    // Always ask both questions when the app opens; the folder window starts where you saved last time.
    fn first_run(&mut self, d: &mut Dialogs) -> bool {
        (!self.ps5.is_empty() || self.pick_ps5(d)) && self.pick_dest(d)
    }
    fn on_drop(&mut self, path: &str, d: &mut Dialogs) {
        self.use_ps5(path, d);
    }
    fn ready(&self) -> Option<String> {
        if self.ps5.is_empty() {
            return Some("First choose your decrypted PS5 save zip (step 1).".into());
        }
        if self.dest.is_empty() {
            return Some(match self.emu {
                Emu::Mandy => "Now choose where to save the zip for Mandy (step 2).".into(),
                Emu::Vodka => "Now choose VODKA's data folder (step 2). Start the game in VODKA once if it has never run.".into(),
                Emu::LarpCity => "Now choose LarpCity's data folder (step 2): the data folder in your Larp folder.".into(),
                Emu::Victory => "Now choose where to save it: your game's Saves folder (step 2).".into(),
            });
        }
        None
    }
    fn job(&self) -> Job {
        let (ps5, dest, emu) = (PathBuf::from(&self.ps5), PathBuf::from(&self.dest), self.emu);
        Box::new(move |log| ps5_to_victory::run(&ps5, &dest, emu, log).map(|o| (o.zip, o.converted, o.skipped)))
    }
    fn option(&self, _i: usize) -> usize {
        match self.emu {
            Emu::Victory => 0,
            Emu::Mandy => 1,
            Emu::Vodka => 2,
            Emu::LarpCity => 3,
        }
    }
    fn set_option(&mut self, _i: usize, choice: usize) {
        self.emu = match choice {
            1 => Emu::Mandy,
            2 => Emu::Vodka,
            3 => Emu::LarpCity,
            _ => Emu::Victory,
        };
        self.settings.set("emu", &self.emu.name().to_lowercase());
        self.dest = dest_for(&self.settings, self.emu); // each emulator remembers its own folder
    }
    fn success(&self, done: &Done) -> (String, Vec<(String, bool, Option<ui::Color32>)>) {
        let n = done.1;
        let mut next = if self.emu.is_direct() {
            let e = self.emu.display();
            vec![
                (format!("Next: start the game in {e} and load your save. Your PS5 saves are already in {e}'s save folder."), true, None),
                (format!("{e}'s old saves were backed up first (Show details says where), and your {e} profile and settings were kept."), false, None),
            ]
        } else if self.emu == Emu::Mandy {
            vec![
                ("Next: close the game. In the Leonida launcher open Saves, press Restore …, and pick this zip.".to_string(), true, None),
                ("Mandy backs up your current saves first and keeps your own profile and settings. Then start the game and load your save.".to_string(), false, None),
            ]
        } else {
            vec![
                ("Next: in the game press F1 › IMPORT SAVE, pick this zip, and restart the game.".to_string(), true, None),
                ("Victory puts the import in place at the next start, after saving your old save as \"backup before import\".".to_string(), false, None),
            ]
        };
        if !done.2.is_empty() {
            next.push((format!("Skipped (damaged, no good copy): {}", done.2.join(", ")), true, None));
        }
        (format!("✓  {} save{} converted", n, if n == 1 { "" } else { "s" }), next)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 2 {
        let (ps5, dest) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
        let job: Job = Box::new(move |log| ps5_to_victory::run(&ps5, &dest, Emu::Victory, log).map(|o| (o.zip, o.converted, o.skipped)));
        std::process::exit(ui::headless("ps5-to-victory.log", &args[1], job));
    }
    let settings = Settings::load("settings.json");
    let emu = match settings.get("emu").as_str() {
        "mandy" => Emu::Mandy,
        "vodka" => Emu::Vodka,
        "larpcity" => Emu::LarpCity,
        _ => Emu::Victory,
    };
    let mut app = Ps5ToVictory { ps5: String::new(), dest: dest_for(&settings, emu), emu, settings };
    if let Some(p) = args.first().filter(|p| Path::new(p).is_file()) {
        // a PS5 zip was dropped onto the .exe
        if victory_to_ps5::zip_kind(Path::new(p)) != Some("victory") {
            app.ps5 = ui::norm(Path::new(p));
        }
    }
    let _ = ui::run(app);
}
