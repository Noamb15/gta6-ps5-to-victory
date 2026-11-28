//! gta6save: the command-line converter.
//!
//!   gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
//!   gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]
//!
//! Double-clicked (no arguments), it asks its questions in the window instead, and waits for Enter
//! before closing so the result can be read.

use gta6save::{ps5_to_victory, victory, victory_to_ps5, Error};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

const USAGE: &str = "GTA VI save converter (PS5 <-> Victory)

  gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
  gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]

Run it without anything after the name (or double-click it) to be asked step by step.
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        let code = interactive();
        std::process::exit(code);
    }
    let mut log = |s: &str| println!("{}", s);
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let result = match args.first().map(|s| s.as_str()) {
        Some("ps5-to-victory") if (2..=3).contains(&args.len()) => {
            println!("GTA VI  PS5 save -> Victory import zip\n");
            let target = args.get(2).map(PathBuf::from).unwrap_or(cwd);
            ps5_to_victory::run(&PathBuf::from(&args[1]), &target, &mut log).map(|_| ps5_to_victory::NEXT_STEPS)
        }
        Some("victory-to-ps5") if (2..=4).contains(&args.len()) => {
            println!("GTA VI  Victory save -> PS5 save\n");
            let source = args.get(2).filter(|s| s.as_str() != "-").map(PathBuf::from);
            let target = args.get(3).map(PathBuf::from).unwrap_or(cwd);
            victory_to_ps5::run(&PathBuf::from(&args[1]), source.as_deref(), &target, &mut log).map(|_| victory_to_ps5::NEXT_STEPS)
        }
        _ => {
            print!("{}", USAGE);
            std::process::exit(2);
        }
    };
    std::process::exit(report(result));
}

fn report(result: gta6save::Result<&str>) -> i32 {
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
    println!("GTA VI save converter (PS5 <-> Victory)");
    println!("Made by Noamb15 (@BusiNoam on X)  -  https://github.com/Noamb15/gta6-ps5-to-victory\n");
    println!("Tip: the windows apps PS5-save-to-Victory.exe and Victory-save-to-PS5.exe do the same with buttons.\n");
    println!("What do you want to do?");
    println!("  1) PS5 save  ->  Victory");
    println!("  2) Victory save  ->  PS5   (NOT TESTED YET on a real PS5: keep a backup of your PS5 save)\n");
    let choice = loop {
        match ask("Type 1 or 2 and press Enter: ").as_deref() {
            None => return 2,
            Some("1") => break 1,
            Some("2") => break 2,
            _ => println!("  Please type 1 or 2."),
        }
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut log = |s: &str| println!("{}", s);
    println!();
    let code = if choice == 1 {
        let Some(ps5) = ask_path("Drag your DECRYPTED PS5 save zip (from Garlic Save Manager) into this window, then press Enter:\n> ", false)
        else {
            return 2;
        };
        let Some(dest) = ask_path(
            "\nWhere to save? Drag your game's Saves folder (next to game_scarlett_master.exe) here,\nor just press Enter to save it next to this program:\n> ",
            true,
        ) else {
            return 2;
        };
        let target = if dest.is_empty() { cwd } else { PathBuf::from(dest) };
        println!("\nGTA VI  PS5 save -> Victory import zip\n");
        report(ps5_to_victory::run(Path::new(&ps5), &target, &mut log).map(|_| ps5_to_victory::NEXT_STEPS))
    } else {
        let found = victory::victory_save_folder();
        let q = match &found {
            Some(f) => format!(
                "Your Victory saves: press Enter to use this PC's ({}),\nor drag a zip made by F1 > EXPORT SAVE here:\n> ",
                f.parent().and_then(|p| p.parent()).map(|p| p.to_string_lossy().to_string()).unwrap_or_default()
            ),
            None => "No Victory saves found on this PC. Drag a zip made by F1 > EXPORT SAVE here:\n> ".to_string(),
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
        let src = (!source.is_empty()).then(|| PathBuf::from(&source));
        println!("\nGTA VI  Victory save -> PS5 save\n");
        report(victory_to_ps5::run(Path::new(&ps5), src.as_deref(), &target, &mut log).map(|_| victory_to_ps5::NEXT_STEPS))
    };
    pause();
    code
}
