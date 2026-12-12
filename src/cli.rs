//! The command line: one conversion from its arguments. Used by gta6save.exe and by the app when it is
//! started with arguments (then it runs without a window and writes its log next to the result).

use crate::victory::Emu;
use crate::victory_to_ps5::{Console, Options, Pack};
use crate::{emu_to_emu, ps5_to_victory, victory_to_ps5, Error, Log, Result};
use std::path::{Path, PathBuf};

/// One side of a conversion: the PS5, or a PC emulator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Ps5,
    Pc(Emu),
}

impl Side {
    /// "ps5", or an emulator's key (see Emu::from_key).
    pub fn parse(k: &str) -> Option<Side> {
        if k.trim().trim_start_matches('-').eq_ignore_ascii_case("ps5") {
            Some(Side::Ps5)
        } else {
            Emu::from_key(k).map(Side::Pc)
        }
    }
    pub fn display(self) -> &'static str {
        match self {
            Side::Ps5 => "PS5",
            Side::Pc(e) => e.display(),
        }
    }
}

pub const USAGE: &str = "GTA VI save converter: PS5 <-> any PC emulator, and PC emulator <-> PC emulator

  gta6save <from> <to> ...
      from / to: ps5, victory, mandy, vodka, larpcity, minixs, larp-amd, victory-bogdy,
                 justcity, victory-xmem, darner, revictory, revictory-rdna3, kestrel-next,
                 victory-rx580, leila, other (any build with the same save files)

  PS5 -> emulator:       gta6save ps5 <emulator> <decrypted PS5 save> [where to save]
  emulator -> PS5:       gta6save <emulator> ps5 <decrypted PS5 save zip> [its saves, or -] [where to save]
                           [--normal-ps5] [--per-save | --all-in-one]
  emulator -> emulator:  gta6save <emulator> <emulator> [its saves, or -] [where to save]

  its saves:      a data folder, a save folder or a save zip. - (or nothing) = the one on this PC.
  where to save:  Victory: your game's Saves folder (or a .zip name). Mandy: any folder (or a .zip name).
                  Every other emulator: its data folder (found by itself when left out). The saves go
                  straight in, after a backup of the ones there, and never while it runs.
                  PS5: a folder or a .zip name.
  --normal-ps5    for a normal (not jailbroken) PS5: files and steps for garlicsaves.com
                  (default: a jailbroken PS5 with Garlic Save Manager's IMPORT)
  --per-save | --all-in-one   one zip per save, or all in one zip

  The older forms still work:
  gta6save ps5-to-victory <decrypted PS5 save> [where to save] [--mandy | --vodka | --larpcity | --<emulator>]
  gta6save victory-to-ps5 <decrypted PS5 save zip> [saves, or -] [where to save] [--<emulator>] [--normal-ps5] ...

Run it without anything after the name (or double-click it) to be asked step by step.
";

fn usage_error(msg: &str) -> Error {
    Error::user(format!("{}\n\n{}", msg, USAGE))
}

/// Where the saves go when no place was given: a direct emulator's data folder on this PC, else `cwd`.
pub fn default_target(to: Side, cwd: &Path) -> Result<PathBuf> {
    match to {
        Side::Pc(e) if e.is_direct() => e.data_folder().ok_or_else(|| {
            Error::user(format!(
                "{d}'s data folder wasn't found on this PC. Give it as the place to save ({}).\nStart the game in {d} once if it has never run.",
                e.data_hint(),
                d = e.display()
            ))
        }),
        _ => Ok(cwd.to_path_buf()),
    }
}

/// The PS5 options from the flags.
pub fn ps5_options(flags: &[String]) -> Options {
    let console = if flags.iter().any(|f| f == "--normal-ps5") { Console::Normal } else { Console::Jailbroken };
    let mut opts = Options::for_console(console);
    if flags.iter().any(|f| f == "--per-save") {
        opts.pack = Pack::PerSave;
    }
    if flags.iter().any(|f| f == "--all-in-one") {
        opts.pack = Pack::AllInOne;
    }
    opts
}

/// One conversion, any direction. `source`: the PC saves (None = the emulator's on this PC); `ps5`: the
/// decrypted PS5 save (the saves when coming from the PS5, the template when going to it). Returns the
/// result's path, how many saves, the skipped ones, and the "what next" text.
pub fn convert(from: Side, to: Side, ps5: Option<&Path>, source: Option<&Path>, target: &Path, opts: Options, log: Log) -> Result<(PathBuf, usize, Vec<String>, String)> {
    match (from, to) {
        (Side::Ps5, Side::Ps5) => Err(Error::user("Both sides are the PS5. Pick a PC emulator on one side.")),
        (Side::Ps5, Side::Pc(e)) => {
            let ps5 = ps5.ok_or_else(|| Error::user("Choose your decrypted PS5 save."))?;
            let o = ps5_to_victory::run(ps5, target, e, log)?;
            Ok((o.zip, o.converted, o.skipped, ps5_to_victory::next_steps(e)))
        }
        (Side::Pc(e), Side::Ps5) => {
            let ps5 = ps5.ok_or_else(|| Error::user("Choose your decrypted PS5 save zip (from YOUR PS5)."))?;
            let src = emu_to_emu::source_path(source, e)?;
            let o = victory_to_ps5::run(ps5, Some(&src), target, opts, log)?;
            let (main, more) = victory_to_ps5::next_steps(opts, o.converted);
            Ok((o.zip, o.converted, o.skipped, format!("{}\n{}", main, more)))
        }
        (Side::Pc(a), Side::Pc(b)) => {
            let o = emu_to_emu::run(source, a, target, b, log)?;
            Ok((o.zip, o.converted, o.skipped, ps5_to_victory::next_steps(b)))
        }
    }
}

/// The arguments (without the program name) split into plain ones and "--" flags.
pub fn split(all: &[String]) -> (Vec<String>, Vec<String>) {
    let flags = all.iter().filter(|a| a.starts_with("--")).cloned().collect();
    let args = all.iter().filter(|a| !a.starts_with("--")).cloned().collect();
    (args, flags)
}

/// The emulator named by a flag (--vodka, --larpcity, ...), if any; an error for two of them.
fn emu_flag(flags: &[String]) -> Result<Option<Emu>> {
    let named: Vec<Emu> = flags.iter().filter_map(|f| Emu::from_key(f)).collect();
    match named.as_slice() {
        [] => Ok(None),
        [e] => Ok(Some(*e)),
        _ => Err(usage_error("Name only one emulator.")),
    }
}

/// Runs the conversion the arguments ask for. Returns the result's path, the number of saves, the skipped
/// ones and the "what next" text.
pub fn run(all: &[String], cwd: &Path, log: Log) -> Result<(PathBuf, usize, Vec<String>, String)> {
    let (args, flags) = split(all);
    let known_flag = |f: &str| ["--normal-ps5", "--per-save", "--all-in-one"].contains(&f) || Emu::from_key(f).is_some();
    if let Some(bad) = flags.iter().find(|f| !known_flag(f)) {
        return Err(usage_error(&format!("Unknown option: {}", bad)));
    }
    let opts = ps5_options(&flags);
    let path = |i: usize| args.get(i).filter(|s| s.as_str() != "-").map(PathBuf::from);
    let (from, to, rest) = match args.first().map(|s| s.to_lowercase()) {
        Some(c) if c == "ps5-to-victory" => (Side::Ps5, Side::Pc(emu_flag(&flags)?.unwrap_or(Emu::Victory)), 1),
        Some(c) if c == "victory-to-ps5" => (Side::Pc(emu_flag(&flags)?.unwrap_or(Emu::Victory)), Side::Ps5, 1),
        Some(_) => match (args.first().and_then(|a| Side::parse(a)), args.get(1).and_then(|a| Side::parse(a))) {
            (Some(f), Some(t)) => {
                if emu_flag(&flags)?.is_some() {
                    return Err(usage_error("Name the emulators as <from> <to>, not with --."));
                }
                (f, t, 2)
            }
            _ => return Err(usage_error("Say what to convert: <from> <to>, for example: gta6save ps5 vodka ...")),
        },
        None => return Err(usage_error("Say what to convert.")),
    };
    log(&format!("GTA VI  {} save -> {}\n", from.display(), to.display()));
    let (ps5, source, target) = match (from, to) {
        (Side::Ps5, _) => (path(rest), None, path(rest + 1)),
        (_, Side::Ps5) => (path(rest), path(rest + 1), path(rest + 2)),
        _ => (None, path(rest), path(rest + 1)),
    };
    let max = match (from, to) {
        (_, Side::Ps5) => rest + 3,
        _ => rest + 2,
    };
    if args.len() > max {
        return Err(usage_error("Too many paths."));
    }
    if matches!(from, Side::Ps5) || matches!(to, Side::Ps5) {
        if ps5.is_none() {
            return Err(usage_error("Give your decrypted PS5 save."));
        }
    }
    let target = match target {
        Some(t) => t,
        None => default_target(to, cwd)?,
    };
    convert(from, to, ps5.as_deref(), source.as_deref(), &target, opts, log)
}
