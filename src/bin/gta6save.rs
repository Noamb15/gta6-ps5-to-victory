//! gta6save: the command-line converter.
//!
//!   gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
//!       [--mandy | --vodka | --larpcity]
//!   gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]
//!       [--mandy | --vodka | --larpcity] [--normal-ps5] [--per-save | --all-in-one]
//!
//! Double-clicked (no arguments), it asks its questions in the window instead, and waits for Enter
//! before closing so the result can be read.

use gta6save::victory_to_ps5::{Console, Options, Pack};
use gta6save::victory::Emu;
use gta6save::{ps5_to_victory, victory_to_ps5, Error};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

const USAGE: &str = "GTA VI save converter (PS5 <-> Victory / Mandy / VODKA / LarpCity)

  gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
      [--mandy]        make the zip for Mandy (Leonida launcher > Saves > Restore) instead of Victory
      [--vodka]        put the saves straight into VODKA's save folder (backs up VODKA's saves first;
                       where to save: VODKA's data folder, found by itself if left out)
      [--larpcity]     the same for LarpCity (where to save: the data folder in your Larp folder)
  gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]
      [--mandy | --vodka | --larpcity]   with - (or nothing): use this PC's Mandy, VODKA or LarpCity saves
                       instead of Victory's
      [--normal-ps5]   for a normal (not jailbroken) PS5: files and steps for garlicsaves.com
                       (default: a jailbroken PS5 with Garlic Save Manager's IMPORT)
      [--per-save | --all-in-one]   one zip per save, or all in one zip
                       (default: all in one for a jailbroken PS5, one zip per save for --normal-ps5)

Run it without anything after the name (or double-click it) to be asked step by step.
";

fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let flags: Vec<String> = all.iter().filter(|a| a.starts_with("--")).cloned().collect();
    let args: Vec<String> = all.into_iter().filter(|a| !a.starts_with("--")).collect();
    if args.is_empty() && flags.is_empty() {
        let code = interactive();
        std::process::exit(code);
    }
    let mut log = |s: &str| println!("{}", s);
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let result = match args.first().map(|s| s.as_str()) {
        Some("ps5-to-victory") if (2..=3).contains(&args.len()) && flags.len() <= 1 && flags.iter().all(|f| f == "--mandy" || f == "--vodka" || f == "--larpcity") => {
            let emu = match flags.first().map(|f| f.as_str()) {
                Some("--mandy") => Emu::Mandy,
                Some("--vodka") => Emu::Vodka,
                Some("--larpcity") => Emu::LarpCity,
                _ => Emu::Victory,
            };
            println!("GTA VI  PS5 save -> {}\n", emu.display());
            let target = match (args.get(2), emu) {
                (Some(t), _) => PathBuf::from(t),
                (None, e) if e.is_direct() => match e.save_folder() {
                    Some(f) => f,
                    None => {
                        let e = e.display();
                        println!("ERROR: {e}'s save folder wasn't found on this PC. Give {e}'s data folder after the PS5 save.");
                        std::process::exit(1);
                    }
                },
                (None, _) => cwd,
            };
            ps5_to_victory::run(&PathBuf::from(&args[1]), &target, emu, &mut log).map(|_| ps5_to_victory::next_steps(emu).to_string())
        }
        Some("victory-to-ps5") if (2..=4).contains(&args.len()) => {
            let known = ["--mandy", "--vodka", "--larpcity", "--normal-ps5", "--per-save", "--all-in-one"];
            if let Some(bad) = flags.iter().find(|f| !known.contains(&f.as_str())) {
                println!("Unknown option: {}\n", bad);
                print!("{}", USAGE);
                std::process::exit(2);
            }
            let console = if flags.iter().any(|f| f == "--normal-ps5") { Console::Normal } else { Console::Jailbroken };
            let mut opts = Options::for_console(console);
            if flags.iter().any(|f| f == "--per-save") {
                opts.pack = Pack::PerSave;
            }
            if flags.iter().any(|f| f == "--all-in-one") {
                opts.pack = Pack::AllInOne;
            }
            let from = if flags.iter().any(|f| f == "--larpcity") {
                Emu::LarpCity
            } else if flags.iter().any(|f| f == "--vodka") {
                Emu::Vodka
            } else if flags.iter().any(|f| f == "--mandy") {
                Emu::Mandy
            } else {
                Emu::Victory
            };
            println!("GTA VI  {} save -> PS5 save\n", from.display());
            let mut source = args.get(2).filter(|s| s.as_str() != "-").map(PathBuf::from);
            if source.is_none() && from != Emu::Victory {
                match from.save_folder() {
                    Some(f) => source = Some(f),
                    None => {
                        println!("ERROR: No {} saves found on this PC.", from.display());
                        std::process::exit(1);
                    }
                }
            }
            let target = args.get(3).map(PathBuf::from).unwrap_or(cwd);
            victory_to_ps5::run(&PathBuf::from(&args[1]), source.as_deref(), &target, opts, &mut log).map(|o| next_text(opts, o.converted))
        }
        _ => {
            print!("{}", USAGE);
            std::process::exit(2);
        }
    };
    std::process::exit(report(result));
}

/// The "what to do next" text for Victory -> PS5.
fn next_text(opts: Options, n: usize) -> String {
    let (main, more) = victory_to_ps5::next_steps(opts, n);
    format!("{}\n{}", main, more)
}

fn report(result: gta6save::Result<String>) -> i32 {
    match result {
        Ok(next) => {
            println!("{}", next);
            0
        }
        Err(Error::User(m)) => {
            println!("\nERROR: {}", m);
            1
        }
        Err(Error::Other(m)) => {
            println!("\nERROR: {}", m);
            2
        }
    }
}

// -------------------------------------------------------------------------------------------------
// Step by step (double-clicked)
// -------------------------------------------------------------------------------------------------

/// One answer typed or dragged into the window. None when the input has ended.
fn ask(question: &str) -> Option<String> {
    print!("{}", question);
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).ok()? == 0 {
        return None;
    }
    // a file dragged into the window arrives in quotes
    Some(line.trim().trim_matches('"').trim().to_string())
}

/// Asks until the answer is an existing file or folder (or empty, when `empty_ok`).
fn ask_path(question: &str, empty_ok: bool) -> Option<String> {
    loop {
        let a = ask(question)?;
        if a.is_empty() && empty_ok {
            return Some(a);
        }
        if !a.is_empty() && Path::new(&a).exists() {
            return Some(a);
        }
        println!("  Can't find that. Drag the file or folder into this window, or type its full path.\n");
    }
}

fn pause() {
    print!("\nPress Enter to close this window...");
    let _ = std::io::stdout().flush();
    let mut s = String::new();
    let _ = std::io::stdin().lock().read_line(&mut s);
}

fn interactive() -> i32 {
    println!("GTA VI save converter (PS5 <-> Victory / Mandy / VODKA / LarpCity)");
    println!("Made by Noamb15 (@BusiNoam on X)  -  https://github.com/Noamb15/gta6-ps5-to-victory\n");
    println!("Tip: the windows apps PS5-save-to-Victory.exe and Victory-save-to-PS5.exe do the same with buttons.\n");
    println!("What do you want to do?");
    println!("  1) PS5 save  ->  Victory");
    println!("  2) PS5 save  ->  Mandy (Leonida launcher)");
    println!("  3) PS5 save  ->  VODKA");
    println!("  4) PS5 save  ->  LarpCity");
    println!("  5) Victory save  ->  PS5");
    println!("  6) Mandy save  ->  PS5");
    println!("  7) VODKA save  ->  PS5");
    println!("  8) LarpCity save  ->  PS5\n");
    let choice = loop {
        match ask("Type 1 to 8 and press Enter: ").as_deref() {
            None => return 2,
            Some(c @ ("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8")) => break c.parse::<u8>().unwrap(),
            _ => println!("  Please type a number from 1 to 8."),
        }
    };
    let emu = match choice {
        2 | 6 => Emu::Mandy,
        3 | 7 => Emu::Vodka,
        4 | 8 => Emu::LarpCity,
        _ => Emu::Victory,
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut log = |s: &str| println!("{}", s);
    println!();
    let code = if choice <= 4 {
        let Some(ps5) = ask_path("Drag your DECRYPTED PS5 save zip (from Garlic Save Manager) into this window, then press Enter:\n> ", false)
        else {
            return 2;
        };
        let direct = if emu.is_direct() { emu.save_folder() } else { None };
        let q = match emu {
            Emu::Victory => "\nWhere to save? Drag your game's Saves folder (next to game_scarlett_master.exe) here,\nor just press Enter to save it next to this program:\n> ".to_string(),
            Emu::Mandy => "\nWhere to save? Drag a folder here, or just press Enter to save it next to this program:\n> ".to_string(),
            e => match &direct {
                Some(f) => format!(
                    "\nClose {d} first. Press Enter to put the saves into this PC's {d} ({}),\nor drag {d}'s data folder here:\n> ",
                    f.to_string_lossy(),
                    d = e.display()
                ),
                None => format!("\nClose {d} first. Drag {d}'s data folder here ({}):\n> ", e.data_hint(), d = e.display()),
            },
        };
        let Some(dest) = ask_path(&q, !emu.is_direct() || direct.is_some()) else {
            return 2;
        };
        let target = match (dest.is_empty(), emu) {
            (false, _) => PathBuf::from(dest),
            (true, e) if e.is_direct() => direct.clone().unwrap_or(cwd),
            (true, _) => cwd,
        };
        println!("\nGTA VI  PS5 save -> {}\n", emu.display());
        report(ps5_to_victory::run(Path::new(&ps5), &target, emu, &mut log).map(|_| ps5_to_victory::next_steps(emu).to_string()))
    } else {
        let found = emu.save_folder();
        let zip_from = match emu {
            Emu::Victory => "F1 > EXPORT SAVE",
            Emu::Mandy => "the Leonida launcher's Saves > Back up",
            Emu::Vodka | Emu::LarpCity => "this app before a PS5 import (save-backups)",
        };
        let q = match &found {
            Some(f) => format!(
                "Your {} saves: press Enter to use this PC's ({}),\nor drag a zip made by {} here:\n> ",
                emu.display(),
                f.parent().and_then(|p| p.parent()).map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                zip_from
            ),
            None => format!("No {} saves found on this PC. Drag a zip made by {} here:\n> ", emu.display(), zip_from),
        };
        let Some(source) = ask_path(&q, found.is_some()) else {
            return 2;
        };
        let Some(ps5) = ask_path("\nDrag your DECRYPTED PS5 save zip (from Garlic Save Manager, made from YOUR PS5) here:\n> ", false) else {
            return 2;
        };
        let Some(dest) = ask_path("\nWhere to save? Drag a folder here, or just press Enter to save it next to this program:\n> ", true) else {
            return 2;
        };
        let target = if dest.is_empty() { cwd } else { PathBuf::from(dest) };
        // Victory: nothing = this PC's Victory saves; the others: nothing = that emulator's save folder
        let src = if !source.is_empty() { Some(PathBuf::from(&source)) } else if emu != Emu::Victory { found.clone() } else { None };
        println!("\nWhich PS5 is it for?");
        println!("  1) a jailbroken PS5: you import with Garlic Save Manager");
        println!("  2) a normal PS5: you encrypt on garlicsaves.com with your account ID\n");
        let console = loop {
            match ask("Type 1 or 2 and press Enter: ").as_deref() {
                None => return 2,
                Some("1") => break Console::Jailbroken,
                Some("2") => break Console::Normal,
                _ => println!("  Please type 1 or 2."),
            }
        };
        let opts = Options::for_console(console);
        println!("\nGTA VI  {} save -> PS5 save\n", emu.display());
        report(victory_to_ps5::run(Path::new(&ps5), src.as_deref(), &target, opts, &mut log).map(|o| next_text(opts, o.converted)))
    };
    pause();
    code
}
