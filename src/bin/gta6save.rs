//! gta6save: the command-line converter.
//!
//!   gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
//!   gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]

use gta6save::{ps5_to_victory, victory_to_ps5, Error};
use std::path::PathBuf;

const USAGE: &str = "GTA VI save converter (PS5 <-> Victory)

  gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
  gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
    match result {
        Ok(next) => println!("{}", next),
        Err(Error::User(m)) => {
            println!("\nERROR: {}", m);
            std::process::exit(1);
        }
        Err(Error::Other(m)) => {
            println!("\nERROR: {}", m);
            std::process::exit(2);
        }
    }
}
