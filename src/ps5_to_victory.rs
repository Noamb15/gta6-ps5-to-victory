//! PS5 save -> Victory import zip.
//!
//! Give it your PS5 GTA VI save, already decrypted by a PS5 save tool (the zip from Garlic Save
//! Manager, a folder, or a single SARC file). It makes a zip for Victory's F1 menu > IMPORT SAVE:
//! saves/<player>/<title>/<slot>/v1/{0,1,manifest}, plus this PC's Victory profile if it is found.

use crate::asav::{self, HDR};
use crate::files::{self, free_name};
use crate::params::{self, Params};
use crate::victory::{self, build_header_file, build_manifest, slot_folder, Container, Emu};
use crate::{Error, Log, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const OUT_NAME: &str = "PS5 save for Victory import.zip";

pub const NEXT_STEPS: &str = "Next: make sure this zip is in the Saves folder next to your game (where Victory puts its\nexport zips). In the game press F1 > IMPORT SAVE, pick it, and restart the game.";
pub const OUT_NAME_MANDY: &str = "PS5 save for Mandy restore.zip";
pub const NEXT_STEPS_MANDY: &str = "Next: close the game. In the Leonida launcher open Saves, press Restore ..., and pick this zip.\nMandy backs up your current saves first. Then start the game and load your save.";

/// The zip name and the next steps for each emulator.
pub fn out_name(emu: Emu) -> &'static str {
    match emu {
        Emu::Victory => OUT_NAME,
        Emu::Mandy => OUT_NAME_MANDY,
    }
}
pub fn next_steps(emu: Emu) -> &'static str {
    match emu {
        Emu::Victory => NEXT_STEPS,
        Emu::Mandy => NEXT_STEPS_MANDY,
    }
}

/// Every PS5 story save, wherever it is: {slot: [(label, raw), ...]} with the best copy first, and notes
/// about files that look like GTA VI saves but can't be used.
///   - manual saves:  sdimg_SAVEDATASARCnnnn/SARCnnnn
///   - the autosave:  sdimg_sce_sdmemory/memory.dat  (a 2 MB file; the save is at its start)
///   - backup copies: sdimg_sce_bu_* (used only if the main copy is missing or damaged)
/// The encrypted save inside a "SLAYER1" file (chives.dat), if it is one:
/// "SLAYER1\0", u32 version, then entries of (u32 name length, name, u64 size, data).
pub fn unwrap_slayer(data: &[u8]) -> Option<Vec<u8>> {
    slayer_asav(data).map(|(_, body)| body.to_vec())
}

pub(crate) fn slayer_asav(data: &[u8]) -> Option<(&[u8], &[u8])> {
    if !data.starts_with(b"SLAYER1\0") {
        return None;
    }
    let mut remaining = data.get(12..)?; // magic (8) + version (4)
    while !remaining.is_empty() {
        let (name_len, rest) = remaining.split_first_chunk::<4>()?;
        let (name, rest) = rest.split_at_checked(u32::from_le_bytes(*name_len) as usize)?;
        let (size, rest) = rest.split_first_chunk::<8>()?;
        let (body, next) = rest.split_at_checked(usize::try_from(u64::from_le_bytes(*size)).ok()?)?;
        if body.starts_with(b"ASAV") {
            return Some((name, body));
        }
        remaining = next;
    }
    None
}

pub fn read_ps5_saves(path: &Path) -> Result<(BTreeMap<String, Vec<(String, Vec<u8>)>>, Vec<String>)> {
    let mut found: BTreeMap<String, Vec<((bool, u64), String, Vec<u8>)>> = BTreeMap::new();
    let mut notes: Vec<String> = Vec::new();
    for (name, data) in files::iter_files(path)? {
        // Some PS5 save tools keep the original encrypted save inside chives.dat ("SLAYER1" format), next to
        // a fully decrypted copy: use the original from inside.
        let data = match unwrap_slayer(&data) {
            Some(inner) => inner,
            None => data,
        };
        let short = files::short_name(&name);
        let stripped: &[u8] = {
            let skip = data.iter().take_while(|b| [0xEF, 0xBB, 0xBF, b' ', b'\r', b'\n', b'\t'].contains(b)).count();
            &data[skip..]
        };
        if data.starts_with(b"JSAV") || stripped.starts_with(b"{\"CodeSaveBlocks\":[") {
            notes.push(format!(
                "{} is save data that was already fully decrypted (JSAV/JSON). This tool needs the\n    zip straight from your PS5 save tool (for example Garlic Save Manager).",
                short
            ));
            continue;
        }
        if !data.starts_with(b"ASAV") || data.len() < HDR {
            continue;
        }
        let Ok(hdr) = asav::parse_header(&data) else { continue };
        if !hdr.slot.starts_with("SARC") {
            continue; // Player / settings files: not needed
        }
        if hdr.version == 2 {
            notes.push(format!("{} ({}) is already an Xbox/Victory save, not a PS5 save.", short, hdr.slot));
            continue;
        }
        if hdr.version != 1 {
            notes.push(format!(
                "{} ({}) uses save format version {}, which this tool does not know yet\n    (maybe a newer game update). Please open an issue on GitHub.",
                short, hdr.slot, hdr.version
            ));
            continue;
        }
        if hdr.flags != 0x180 {
            notes.push(format!(
                "{} ({}) has unusual save flags 0x{:X}, which this tool does not know.\n    Please open an issue on GitHub.",
                short, hdr.slot, hdr.flags
            ));
            continue;
        }
        let is_backup = name.replace('\\', "/").contains("sce_bu"); // PS5 backup copies live in sdimg_sce_bu_*
        let label = format!("{}{}", short, if is_backup { " (PS5 backup copy)" } else { "" });
        found.entry(hdr.slot.clone()).or_default().push(((!is_backup, hdr.timestamp), label, data));
    }
    notes.sort();
    notes.dedup();
    if found.is_empty() {
        if !notes.is_empty() {
            return Err(Error::user(format!(
                "No PS5 story saves this tool can use were found in:\n  {}\n\n- {}",
                path.to_string_lossy(),
                notes.join("\n- ")
            )));
        }
        return Err(Error::user(format!(
            "No PS5 GTA VI story saves (SARC files) were found in:\n  {}\n\nIt has to be your PS5 save AFTER decrypting it.\n\nGet the decrypted one in Garlic Save Manager: BROWSE > the dots next to GTA VI >\nExport All Decrypted. That gives PPSA38500_saves_dec.zip, with folders like\n'sdimg_SAVEDATASARC0000' that have a file called 'SARC0000' inside.\n(Export All Saves gives PPSA38500_saves.zip, which is still encrypted.)",
            path.to_string_lossy()
        )));
    }
    let mut out = BTreeMap::new();
    for (slot, mut cands) in found {
        cands.sort_by(|a, b| b.0.cmp(&a.0)); // main copy first, then newest (stable)
        out.insert(slot, cands.into_iter().map(|(_, l, d)| (l, d)).collect());
    }
    Ok((out, notes))
}

/// The zip Victory's F1 > IMPORT SAVE reads (no 'storage' folder, so Victory keeps the player's own), or
/// for Mandy the zip its launcher's Saves > Restore reads: the same files, with paths starting at the user
/// folder ("<user>/<scid>/<container>/v<N>/<file>") and no folder entries, as Mandy's restore checks.
pub fn write_import_zip(out: &Path, slots: &[(String, Vec<u8>)], keep: &[Container], emu: Emu) -> Result<()> {
    let root = match emu {
        Emu::Victory => victory::zip_root(),
        Emu::Mandy => format!("{}/{}/", victory::VICTORY_USER, victory::VICTORY_SCID),
    };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for (slot, ver, data) in keep {
        for (fname, bytes) in data {
            files.push((format!("{}{}/{}/{}", root, slot, ver, fname), bytes.clone()));
        }
    }
    for (name, f0) in slots {
        let base = format!("{}{}/v1/", root, slot_folder(name));
        files.push((format!("{}0", base), f0.clone()));
        files.push((format!("{}1", base), build_header_file(f0)));
        files.push((format!("{}manifest", base), build_manifest(name)));
    }
    let mut dirs: Vec<String> = files
        .iter()
        .flat_map(|(p, _)| {
            let parts: Vec<&str> = p.split('/').collect();
            (1..parts.len()).map(move |i| format!("{}/", parts[..i].join("/"))).collect::<Vec<_>>()
        })
        .collect();
    dirs.sort();
    dirs.dedup();
    let when = files::zip_now();
    let mut entries: Vec<(String, bool, zip::CompressionMethod, zip::DateTime, &[u8])> = Vec::new();
    if emu == Emu::Victory {
        for d in &dirs {
            entries.push((d.clone(), true, zip::CompressionMethod::Stored, when, &[]));
        }
    }
    for (p, data) in &files {
        entries.push((p.clone(), false, zip::CompressionMethod::Deflated, when, data.as_slice()));
    }
    files::write_zip(out, &entries)
}

/// target: a folder (the game's Saves folder, or the game folder itself) or a .zip file name.
pub fn output_path(target: &Path, emu: Emu) -> Result<PathBuf> {
    if target.to_string_lossy().to_lowercase().ends_with(".zip") {
        return Ok(target.to_path_buf());
    }
    let mut t = target.to_path_buf();
    if t.join("game_scarlett_master.exe").is_file() {
        t = t.join("Saves"); // the game folder was chosen: use its Saves folder
    }
    std::fs::create_dir_all(&t)?;
    Ok(free_name(&t.join(out_name(emu))))
}

pub struct Outcome {
    pub zip: PathBuf,
    pub converted: usize,
    pub skipped: Vec<String>,
}

fn when(ts: u64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(ts as i64, 0).single().map(|t| t.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

pub(crate) fn pad(s: &str, w: usize) -> String {
    format!("{:<w$}", s, w = w)
}

/// The whole conversion. target: where to save (a folder, or a .zip name); emu: Victory or Mandy.
pub fn run(ps5_path: &Path, target: &Path, emu: Emu, log: Log) -> Result<Outcome> {
    let p: Params = params::load(log)?;
    log(&format!("Reading PS5 save: {}", ps5_path.to_string_lossy()));
    let (ps5, notes) = read_ps5_saves(ps5_path)?;
    log(&format!("  found {} story save(s)", ps5.len()));
    for n in &notes {
        log(&format!("  note: {}", n));
    }
    log("");
    let (mut slots, mut skipped) = (Vec::new(), Vec::new());
    log("Converting:");
    for (name, candidates) in &ps5 {
        let mut done = false;
        for (label, raw) in candidates {
            match asav::convert(&p, raw, 1, 2) {
                Ok((f0, hdr)) => {
                    log(&format!("  {}  {}  {}  OK  (from {})", name, when(hdr.timestamp), pad(&hdr.title, 32), label));
                    slots.push((name.clone(), f0));
                    done = true;
                    break;
                }
                Err(e) => log(&format!("  {}  copy '{}' is damaged ({}), trying the next copy...", name, label, e)),
            }
        }
        if !done {
            log(&format!("  {}  SKIPPED: no undamaged copy of this save was found", name));
            skipped.push(name.clone());
        }
    }
    if slots.is_empty() {
        return Err(Error::user(
            "None of the PS5 saves could be converted, so no zip was made.\n\nIf your saves are not damaged, they may come from a game region or update this tool\ndoes not support yet. Please open an issue on GitHub with the messages above.",
        ));
    }
    if !skipped.is_empty() {
        log("\nNote: if a save was skipped but works on your PS5, please open an issue on GitHub.");
    }
    log("");
    let keep = victory::read_profile(emu, log)?;
    let out = output_path(target, emu)?;
    write_import_zip(&out, &slots, &keep, emu)?;
    let extra = if skipped.is_empty() { String::new() } else { format!(", {} skipped: {}", skipped.len(), skipped.join(", ")) };
    log(&format!("\n{} save(s) converted{}.", slots.len(), extra));
    match emu {
        Emu::Victory => log(&format!("\nDone! Your import file is:\n  {}\n", out.to_string_lossy())),
        Emu::Mandy => log(&format!("\nDone! Your file for Mandy's Saves > Restore is:\n  {}\n", out.to_string_lossy())),
    }
    Ok(Outcome { zip: out, converted: slots.len(), skipped })
}
