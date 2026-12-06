//! Victory (Xbox) save -> PS5 save. The opposite of ps5_to_victory.
//!
//! Give it your Victory saves (this PC's, or a zip from F1 > EXPORT SAVE) and your own decrypted PS5 save
//! (the zip from Garlic Save Manager) as the template: a PS5 save holds files only your PS5 account can
//! make. It writes a zip with only the save folders Garlic Save Manager's IMPORT needs: one per story save
//! (the PS5's main copy, not its sce_bu_ backup copy), plus "HOW TO IMPORT INTO GARLIC.txt".
//! Per story save it changes: the save file (SARCnnnn, or memory.dat for the autosave) and what the PS5
//! load menu shows (SUBTITLE and SAVEDATA_LIST_PARAM in sce_sys/param.sfo).

use crate::asav::{self, HDR};
use crate::files::{self, free_name};
use crate::params;
use crate::ps5_to_victory::{pad, slayer_asav};
use crate::victory;
use crate::{Error, Log, Result};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

pub const OUT_NAME: &str = "Victory save for PS5 (Garlic import).zip";
pub const OUT_NAME_NORMAL: &str = "Victory save for PS5 (garlicsaves.com).zip";
pub const HOW_TO: &str = "HOW TO IMPORT INTO GARLIC.txt";
pub const HOW_TO_NORMAL: &str = "HOW TO PUT IT ON YOUR PS5 (garlicsaves.com).txt";
const AUTOSAVE: &str = "SARC0015"; // on PS5 it lives in sce_sdmemory/memory.dat

/// Which PS5 the saves go to, which decides the steps to put them on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Console {
    /// a jailbroken PS5: Garlic Save Manager's IMPORT (tested on a real PS5)
    Jailbroken,
    /// a normal PS5: encrypt on garlicsaves.com with your account ID, then put it on the PS5
    Normal,
}

/// How the save folders are packed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    /// one zip with all the save folders in one top folder
    AllInOne,
    /// one zip per save (garlicsaves.com's Encrypt takes one save per zip), all in one folder
    PerSave,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Options {
    pub console: Console,
    pub pack: Pack,
}

impl Default for Options {
    fn default() -> Self {
        Options { console: Console::Jailbroken, pack: Pack::AllInOne }
    }
}

impl Options {
    /// The usual way for each PS5: all in one for Garlic's IMPORT, one zip per save for garlicsaves.com.
    pub fn for_console(console: Console) -> Self {
        Options { console, pack: if console == Console::Jailbroken { Pack::AllInOne } else { Pack::PerSave } }
    }
    pub fn out_name(&self) -> &'static str {
        match self.console {
            Console::Jailbroken => OUT_NAME,
            Console::Normal => OUT_NAME_NORMAL,
        }
    }
    fn how_to_name(&self) -> &'static str {
        match self.console {
            Console::Jailbroken => HOW_TO,
            Console::Normal => HOW_TO_NORMAL,
        }
    }
}

/// What to do next: (the main step, the details). `n` = number of saves.
pub fn next_steps(o: Options, n: usize) -> (String, String) {
    let s = if n == 1 { "" } else { "s" };
    match (o.console, o.pack) {
        (Console::Jailbroken, Pack::AllInOne) => (
            format!("Next: unzip it and open the folder inside (PPSA38500). Select all {} folder{} in it (Ctrl+A) and drag them together onto Garlic Save Manager's IMPORT page.", n, s),
            "Don't drag the PPSA38500 folder itself. The how-to file in the zip says which save each folder is. Keep a copy of your original PS5 save.".to_string(),
        ),
        (Console::Jailbroken, Pack::PerSave) => (
            format!("Next: in this folder, unzip all {} zip{} (select them, right-click, Extract). Then drag all the sdimg_ folders together onto Garlic Save Manager's IMPORT page.", n, s),
            "Each zip holds one save. The how-to file in the folder says which save each zip is. Keep a copy of your original PS5 save.".to_string(),
        ),
        (Console::Normal, Pack::PerSave) => (
            format!("Next: open garlicsaves.com › Encrypt, pick your profile (your account ID), and upload the {} zip{} in this folder one at a time. Download each encrypted save and put it on your PS5 the way garlicsaves.com shows.", n, s),
            "Each zip holds one save, as garlicsaves.com wants. Keep a copy of your original PS5 save.".to_string(),
        ),
        (Console::Normal, Pack::AllInOne) => (
            format!("Next: garlicsaves.com › Encrypt takes one save at a time. Unzip this zip, open the PPSA38500 folder, and upload its {} sdimg_ folder{} one by one with \"browse folder\".", n, s),
            "Tip: choose \"One zip per save\" to get ready-to-upload zips instead. Keep a copy of your original PS5 save.".to_string(),
        ),
    }
}

/// The steps in the how-to file, with the saves it holds: (slot, folder, title, zip name if one zip per save).
fn how_to(o: Options, top: &str, import: &[(String, String, String, String)]) -> String {
    let mut t = String::new();
    let line = |t: &mut String, x: &str| {
        t.push_str(x);
        t.push_str("\r\n");
    };
    let n = import.len();
    match o.console {
        Console::Jailbroken => {
            line(&mut t, "GTA VI: your Victory saves, ready to import into your JAILBROKEN PS5 with Garlic Save Manager");
            line(&mut t, "===============================================================================================");
            line(&mut t, "");
            line(&mut t, "Before you start: keep a copy of your original PS5 save (the zip Garlic gave you when you decrypted it).");
            line(&mut t, "");
            if o.pack == Pack::AllInOne {
                line(&mut t, &format!("1. Unzip this zip and open the \"{}\" folder inside it.", top));
                line(&mut t, &format!("2. Select ALL {} folder(s) in it (click one, then press Ctrl+A).", n));
            } else {
                line(&mut t, &format!("1. In this folder, unzip all {} zip(s): select them, right-click, Extract (each holds one save folder).", n));
                line(&mut t, &format!("2. Select ALL {} sdimg_ folder(s) you got (click one, then Ctrl+click the others).", n));
            }
            line(&mut t, "3. In Garlic Save Manager, open the IMPORT tab and drag the selected folders onto it, all together.");
            line(&mut t, "   Garlic imports each folder as its own save and replaces that slot on your PS5.");
            line(&mut t, &format!("   Do NOT drag the \"{}\" folder itself: Garlic would say \"Folder must contain one sce_sys/param.sfo\".", top));
            line(&mut t, "4. Start the game and load your save.");
        }
        Console::Normal => {
            line(&mut t, "GTA VI: your Victory saves, ready to encrypt on garlicsaves.com for a NORMAL (not jailbroken) PS5");
            line(&mut t, "=================================================================================================");
            line(&mut t, "");
            line(&mut t, "Before you start: keep a copy of your original PS5 save.");
            line(&mut t, "");
            line(&mut t, "1. Open https://garlicsaves.com/encrypt and pick your profile (PROFILE / ACCOUNT ID): it must be the PS5");
            line(&mut t, "   account the save goes to.");
            if o.pack == Pack::PerSave {
                line(&mut t, &format!("2. Upload ONE zip from this folder (\"browse zip\") and press Encrypt. Do it for each of the {} zip(s).", n));
            } else {
                line(&mut t, &format!("2. Unzip this zip and open the \"{}\" folder. garlicsaves.com takes ONE save at a time, so upload", top));
                line(&mut t, &format!("   each of its {} sdimg_ folder(s) on its own (\"browse folder\") and press Encrypt each time.", n));
            }
            line(&mut t, "3. Download each encrypted save and put it on your PS5 the way garlicsaves.com shows.");
            line(&mut t, "4. Start the game and load your save.");
        }
    }
    line(&mut t, "");
    line(&mut t, if o.pack == Pack::PerSave { "What each zip is:" } else { "What each folder is:" });
    for (slot, folder, title, zip) in import {
        let what = if slot == AUTOSAVE { "autosave" } else { "story save" };
        let name = if o.pack == Pack::PerSave { zip.as_str() } else { folder.as_str() };
        line(&mut t, &format!("  {}  ->  {} ({}, {})", name, title, what, slot));
    }
    line(&mut t, "");
    line(&mut t, "Not included, on purpose (they stay as they are on your PS5, and you don't need them):");
    line(&mut t, "  sdimg_SAVEDATAPlayer                   your PS5 profile, not story progress. Victory's profile is laid out");
    line(&mut t, "                                         differently (the PS5 one has extra PS5-only fields), so your PS5 keeps its own.");
    line(&mut t, "  sdimg_SAVEDATASettingsProfileSettings  your PS5 game settings. Victory has no such save (it uses settings.xml).");
    line(&mut t, "  sdimg_SAVEDATA00                       an empty save the game makes: just a name, with no save data in it.");
    line(&mut t, "  sdimg_sce_bu_...                       the PS5's backup copies. They point at the same slots as the saves above.");
    line(&mut t, "  any slot Victory has no save for.");
    line(&mut t, "");
    line(&mut t, "Made with https://github.com/Noamb15/gta6-ps5-to-victory");
    t
}

/// A file name made from a save's title (no characters Windows doesn't allow in names).
fn safe_name(s: &str) -> String {
    let mut out: String = s.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    out = out.trim().trim_end_matches('.').to_string();
    out.chars().take(80).collect()
}

/// `path`, or "path (2)", "path (3)"... if it's taken (for a folder).
fn free_dir(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let base = path.to_string_lossy().to_string();
    (2..).map(|n| PathBuf::from(format!("{} ({})", base, n))).find(|p| !p.exists()).unwrap()
}

fn parent(name: &str) -> &str {
    name.trim_end_matches('/').rsplit_once('/').map(|x| x.0).unwrap_or("")
}

/// A quick look at a chosen zip/folder: "ps5" (decrypted PS5 save), "victory" (Victory save) or None.
pub fn zip_kind(path: &Path) -> Option<&'static str> {
    let names: Vec<String> = if path.is_dir() {
        files::iter_files(path).ok()?.into_iter().map(|(n, _)| n.replace('\\', "/")).collect()
    } else {
        let data = std::fs::read(path).ok()?;
        files::read_zip(&data).ok()?.into_iter().map(|e| e.name).collect()
    };
    if names.iter().any(|n| n.contains("sdimg_")) {
        Some("ps5")
    } else if names.iter().any(|n| n.starts_with("saves/") || n.contains("/saves/") || is_container_file(n)) {
        Some("victory")
    } else {
        None
    }
}

/// "<...>/SARC0000~<hash>/v<N>/0": a story save's data file in Victory's / Mandy's layout.
fn is_container_file(n: &str) -> bool {
    let parts: Vec<&str> = n.split('/').collect();
    parts.len() >= 3
        && parts[parts.len() - 1] == "0"
        && parts[parts.len() - 2].strip_prefix('v').map(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).unwrap_or(false)
        && parts[parts.len() - 3].contains('~')
}

/// The story saves in an emulator's save folder (…\saves\<user>\<scid>): the newest complete version of each.
fn read_save_folder(folder: &Path, found: &mut BTreeMap<String, (String, Vec<u8>)>, log: Log) -> Result<()> {
    let mut slots: Vec<String> = std::fs::read_dir(folder)?.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    slots.sort();
    for slot in slots {
        if !slot.starts_with("SARC") || !slot.contains('~') {
            continue;
        }
        let name = slot.split('~').next().unwrap().to_string();
        match victory::read_container(folder, &slot) {
            None => log(&format!("  note: {} could not be read cleanly (is the game saving right now?), skipped", name)),
            Some((ver, files)) => {
                found.insert(name.clone(), (format!("{}/{}", name, ver), files["0"].clone()));
            }
        }
    }
    Ok(())
}

/// {slot: (description, Xbox save bytes)} from this PC's Victory saves (source None), or from a Victory
/// export zip, a Mandy backup zip, or a save folder of either emulator.
pub fn read_victory_saves(source: Option<&Path>, log: Log) -> Result<BTreeMap<String, (String, Vec<u8>)>> {
    let mut found: BTreeMap<String, (String, Vec<u8>)> = BTreeMap::new();
    let folder = match source {
        None => Some(victory::victory_save_folder().ok_or_else(|| {
            Error::user("No Victory saves found on this PC.\nStart the game in Victory and save, or choose a zip from F1 > EXPORT SAVE.")
        })?),
        Some(src) if src.is_dir() => victory::find_save_folder(src),
        Some(_) => None,
    };
    match (source, folder) {
        (None, Some(folder)) => {
            log(&format!("Reading this PC's Victory saves: {}", folder.to_string_lossy()));
            read_save_folder(&folder, &mut found, log)?;
        }
        (Some(_), Some(folder)) => {
            log(&format!("Reading the saves in: {}", folder.to_string_lossy()));
            read_save_folder(&folder, &mut found, log)?;
        }
        (None, None) => unreachable!(),
        (Some(src), None) => {
            log(&format!("Reading saves: {}", src.to_string_lossy()));
            let mut best: BTreeMap<String, (u64, String, Vec<u8>)> = BTreeMap::new();
            for (name, data) in files::iter_files(src)? {
                let norm = name.replace('\\', "/");
                let after = norm.rsplit('!').next().unwrap_or(&norm);
                let parts: Vec<&str> = after.split('/').collect();
                if parts.len() < 3 || parts[parts.len() - 1] != "0" {
                    continue;
                }
                let v = parts[parts.len() - 2];
                let Some(ver) = v.strip_prefix('v').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).and_then(|d| d.parse::<u64>().ok())
                else {
                    continue;
                };
                let slot = parts[parts.len() - 3];
                if !slot.starts_with("SARC") || !slot.contains('~') || !data.starts_with(b"ASAV") {
                    continue;
                }
                let n = slot.split('~').next().unwrap().to_string();
                if best.get(&n).map(|b| ver > b.0).unwrap_or(true) {
                    best.insert(n.clone(), (ver, format!("{}/v{}", n, ver), data));
                }
            }
            found = best.into_iter().map(|(n, (_, d, data))| (n, (d, data))).collect();
        }
    }
    if found.is_empty() {
        if let Some(src) = source {
            if files::iter_files(src).map(|v| v.iter().any(|(n, _)| n.contains("sdimg_"))).unwrap_or(false) {
                return Err(Error::user(
                    "The zip you chose as your Victory saves is a PS5 save, not a Victory save.\nUse your Victory saves folder (step 1 fills it in by itself),\nor choose a zip made by F1 > EXPORT SAVE.",
                ));
            }
        }
        return Err(Error::user("No Victory story saves (SARC) were found there.\nSave in the game first, or choose a zip made by F1 > EXPORT SAVE."));
    }
    Ok(found)
}

/// One entry of the PS5 save (template): name, how it was stored, and its bytes.
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    pub method: zip::CompressionMethod,
    pub modified: Option<zip::DateTime>,
    pub data: Vec<u8>,
}

/// All entries of the decrypted PS5 save, in order. Accepts the Garlic zip (also a zip inside a zip) or
/// an unzipped folder.
pub fn read_template(path: &Path) -> Result<Vec<Entry>> {
    if path.is_dir() {
        // Same layout as the Garlic zip ("PPSA38500/sdimg_.../..."): when the chosen folder holds the
        // sdimg_* folders itself, its name is the first part of every path.
        let holds_sdimg = std::fs::read_dir(path)?.flatten().any(|e| e.file_name().to_string_lossy().starts_with("sdimg_"));
        let base = if holds_sdimg { path.parent().unwrap_or(path).to_path_buf() } else { path.to_path_buf() };
        let mut out = Vec::new();
        collect(path, &base, &mut out)?;
        return Ok(restore_wrapped_saves(out));
    }
    let data = std::fs::read(path)?;
    if !files::is_zip(&data) {
        return Err(Error::user(format!(
            "Not a zip file: {}\nChoose the zip from your PS5 save tool (Garlic Save Manager).",
            path.to_string_lossy()
        )));
    }
    let entries = files::read_zip(&data)?;
    let inner: Vec<&files::ZipEntry> = entries.iter().filter(|e| e.name.to_lowercase().ends_with(".zip")).collect();
    let src = if !entries.iter().any(|e| e.name.contains("sdimg_")) && inner.len() == 1 {
        files::read_zip(&inner[0].data)? // zip inside a zip
    } else {
        entries
    };
    Ok(restore_wrapped_saves(src.into_iter().map(|e| Entry { name: e.name, is_dir: e.is_dir, method: e.method, modified: e.modified, data: e.data }).collect()))
}

/// GarlicTransfer can export a decoded JSAV beside the original game file in chives.dat.
/// Restore the game file in the in-memory template so the normal ASAV replacement path applies.
fn restore_wrapped_saves(mut entries: Vec<Entry>) -> Vec<Entry> {
    let mut originals = BTreeMap::new();
    for entry in &entries {
        let Some((folder, "chives.dat")) = entry.name.rsplit_once('/') else { continue };
        let Some((name, body)) = slayer_asav(&entry.data) else { continue };
        let Ok(header) = asav::parse_header(body) else { continue };
        if header.version != 1 || !header.checksum_ok || !header.slot.starts_with("SARC") {
            continue;
        }
        let expected = if header.slot == AUTOSAVE { "memory.dat" } else { &header.slot };
        if name == expected.as_bytes() {
            originals.entry(format!("{folder}/{expected}")).or_insert((&entry.name, body));
        }
    }

    let replacements: Vec<_> = entries.iter().enumerate().filter_map(|(index, entry)| {
        let (sidecar, body) = originals.get(&entry.name)?;
        entry.data.starts_with(b"JSAV").then(|| (index, (*sidecar).clone(), body.to_vec()))
    }).collect();
    let mut consumed = HashSet::new();
    for (index, sidecar, body) in replacements {
        entries[index].data = body;
        consumed.insert(sidecar);
    }
    // The converted ASAV goes at its actual game path. Leave the old export sidecar out.
    entries.retain(|entry| !consumed.contains(&entry.name));
    entries
}

fn flat_template_title(entries: &[Entry], folder: &str) -> Option<String> {
    let name = format!("{folder}/chives.json");
    let metadata = entries.iter().find(|entry| entry.name == name)?;
    let metadata: serde_json::Value = serde_json::from_slice(&metadata.data).ok()?;
    let title = metadata.get("title_id")?.as_str()?;
    let number = title.strip_prefix("PPSA")?;
    (number.len() == 5 && number.bytes().all(|b| b.is_ascii_digit())).then(|| title.to_owned())
}

fn collect(dir: &Path, base: &Path, out: &mut Vec<Entry>) -> Result<()> {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        if e.file_type()?.is_dir() {
            dirs.push(e.path())
        } else {
            files.push(e.path())
        }
    }
    files.sort();
    dirs.sort();
    for f in files {
        let rel = f.strip_prefix(base).unwrap_or(&f).to_string_lossy().replace('\\', "/");
        out.push(Entry { name: rel, is_dir: false, method: zip::CompressionMethod::Deflated, modified: None, data: std::fs::read(&f)? });
    }
    for d in dirs {
        collect(&d, base, out)?;
    }
    Ok(())
}

/// Where each story save lives in the PS5 save: {slot: [entry index, ...]} (main + backup).
pub fn ps5_slot_files(entries: &[Entry]) -> BTreeMap<String, Vec<usize>> {
    let mut where_ = BTreeMap::new();
    for (i, e) in entries.iter().enumerate() {
        if !e.data.starts_with(b"ASAV") || e.data.len() < HDR {
            continue;
        }
        if let Ok(h) = asav::parse_header(&e.data) {
            if h.slot.starts_with("SARC") && h.version == 1 {
                where_.entry(h.slot).or_insert_with(Vec::new).push(i);
            }
        }
    }
    where_
}

fn sfo_fields(sfo: &[u8]) -> Option<Vec<(String, u16, u32, u32, usize)>> {
    if sfo.len() < 20 || &sfo[..4] != b"\0PSF" {
        return None;
    }
    let (key_table, data_table, count) = (asav::u32_at(sfo, 8) as usize, asav::u32_at(sfo, 12) as usize, asav::u32_at(sfo, 16) as usize);
    let mut out = Vec::new();
    for i in 0..count {
        let at = 20 + 16 * i;
        if at + 16 > sfo.len() {
            return None;
        }
        let key_off = u16::from_le_bytes([sfo[at], sfo[at + 1]]) as usize;
        let fmt = u16::from_le_bytes([sfo[at + 2], sfo[at + 3]]);
        let (len, max_len, data_off) = (asav::u32_at(sfo, at + 4), asav::u32_at(sfo, at + 8), asav::u32_at(sfo, at + 12) as usize);
        let ks = key_table + key_off;
        let ke = sfo.get(ks..)?.iter().position(|&b| b == 0)? + ks;
        out.push((String::from_utf8_lossy(&sfo[ks..ke]).into_owned(), fmt, len, max_len, data_table + data_off));
    }
    Some(out)
}

/// Changes one text field of a PS5 param.sfo in place (within its maximum length).
pub fn set_sfo_string(sfo: &[u8], key: &str, value: &str) -> Option<Vec<u8>> {
    let fields = sfo_fields(sfo)?;
    for (i, (name, fmt, _len, max_len, start)) in fields.into_iter().enumerate() {
        if name != key {
            continue;
        }
        if fmt != 0x0204 {
            return None;
        }
        let mut v = value.to_string();
        while v.len() + 1 > max_len as usize {
            v.pop(); // cut at a character boundary
        }
        let mut raw = v.into_bytes();
        raw.push(0);
        let mut out = sfo.to_vec();
        let end = start + max_len as usize;
        if end > out.len() {
            return None;
        }
        out[start..end].fill(0);
        out[start..start + raw.len()].copy_from_slice(&raw);
        asav::put_u32(&mut out, 20 + 16 * i + 4, raw.len() as u32);
        return Some(out);
    }
    None
}

/// Changes one 4-byte number field of a PS5 param.sfo in place.
pub fn set_sfo_u32(sfo: &[u8], key: &str, value: [u8; 4]) -> Option<Vec<u8>> {
    let (_, fmt, len, _max, start) = sfo_fields(sfo)?.into_iter().find(|f| f.0 == key)?;
    if fmt != 0x0404 || len != 4 || start + 4 > sfo.len() {
        return None;
    }
    let mut out = sfo.to_vec();
    out[start..start + 4].copy_from_slice(&value);
    Some(out)
}

/// The save's "list" number (SAVEDATA_LIST_PARAM): the game keeps it in every save header at 0x154 and
/// in param.sfo, and the PS5 load menu's "(32%)" comes from it.
pub fn list_param(save: &[u8]) -> Option<[u8; 4]> {
    save.get(0x154..0x158)?.try_into().ok()
}

pub fn sfo_string(sfo: &[u8], key: &str) -> Option<String> {
    for (name, _fmt, len, _max, start) in sfo_fields(sfo)? {
        if name == key {
            let raw = sfo.get(start..start + len as usize)?;
            let mut r = raw;
            while let Some((&0, rest)) = r.split_last() {
                r = rest;
            }
            return Some(String::from_utf8_lossy(r).into_owned());
        }
    }
    None
}

pub fn output_path(target: &Path, opts: Options) -> Result<PathBuf> {
    if target.to_string_lossy().to_lowercase().ends_with(".zip") {
        return Ok(target.to_path_buf());
    }
    std::fs::create_dir_all(target)?;
    Ok(free_name(&target.join(opts.out_name())))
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

/// The whole conversion. source None = this PC's Victory saves.
pub fn run(ps5_template: &Path, source: Option<&Path>, target: &Path, opts: Options, log: Log) -> Result<Outcome> {
    let p = params::load(log)?;
    let xbox = read_victory_saves(source, log)?;
    log(&format!("  found {} story save(s)\n", xbox.len()));

    log(&format!("Reading your decrypted PS5 save (template): {}", ps5_template.to_string_lossy()));
    let entries = read_template(ps5_template)?;
    let where_ = ps5_slot_files(&entries);
    if where_.is_empty() {
        if entries.iter().any(|e| e.name.replace('\\', "/").starts_with("saves/") || (e.data.starts_with(b"ASAV") && e.data.get(4..8) == Some(&[2, 0, 0, 0][..])))
        {
            return Err(Error::user(
                "The zip you chose as your PS5 save is a Victory save (made by F1 > EXPORT SAVE),\nnot your PS5 save.\n\nFor your PS5 save, choose the zip from Garlic Save Manager\n(for example PPSA38500_saves_dec.zip, usually in your Downloads).",
            ));
        }
        return Err(Error::user(
            "No PS5 GTA VI story saves were found in the PS5 save you chose.\nIt has to be your PS5 save AFTER decrypting it.\n\nGet the decrypted one in Garlic Save Manager: BROWSE > the dots next to GTA VI >\nExport All Decrypted. That gives PPSA38500_saves_dec.zip, with folders like\n'sdimg_SAVEDATASARC0000' that have a file called 'SARC0000' inside.\n(Export All Saves gives PPSA38500_saves.zip, which is still encrypted.)",
        ));
    }
    log(&format!("  it has these story save slots: {}\n", where_.keys().cloned().collect::<Vec<_>>().join(", ")));

    let mut new: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
    let mut import: Vec<(String, String, String)> = Vec::new(); // (slot, folder in the template, title)
    let (mut done, mut skipped) = (0usize, Vec::new());
    log("Converting:");
    for (slot, (desc, raw)) in &xbox {
        let Some(idxs) = where_.get(slot) else {
            if slot == AUTOSAVE {
                log(&format!(
                    "  {}  SKIPPED: your PS5 save has no autosave yet. Let the game autosave once on your PS5,\n            decrypt it again, and run this again.",
                    slot
                ));
            } else {
                log(&format!(
                    "  {}  SKIPPED: your PS5 save has no {} save yet. Make a save in that slot on your PS5,\n            decrypt it again, and run this again.",
                    slot, slot
                ));
            }
            skipped.push(slot.clone());
            continue;
        };
        let (f, hdr) = match asav::convert(&p, raw, 2, 1) {
            Ok(x) => x,
            Err(e) => {
                log(&format!("  {}  SKIPPED: {}", slot, e));
                skipped.push(slot.clone());
                continue;
            }
        };
        let mut staged: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
        let mut fits = true;
        for &i in idxs {
            let e = &entries[i];
            let data = if e.name.ends_with("memory.dat") {
                if e.data.len() >= f.len() {
                    let mut d = f.clone();
                    d.extend_from_slice(&e.data[f.len()..]); // memory.dat keeps its fixed size; the rest stays as the PS5 left it
                    d
                } else {
                    fits = false; // would not fit the PS5 autosave file
                    break;
                }
            } else {
                f.clone()
            };
            staged.insert(i, data);
            let sfo_name = format!("{}/sce_sys/param.sfo", e.name.rsplit_once('/').map(|x| x.0).unwrap_or(""));
            for (j, e2) in entries.iter().enumerate() {
                if e2.name == sfo_name {
                    // the PS5 load menu shows "<SUBTITLE> (<percent from SAVEDATA_LIST_PARAM>%)"
                    let mut sfo = e2.data.clone();
                    if let Some(s) = set_sfo_string(&sfo, "SUBTITLE", &hdr.title) {
                        sfo = s;
                    }
                    if let Some(s) = list_param(&f).and_then(|v| set_sfo_u32(&sfo, "SAVEDATA_LIST_PARAM", v)) {
                        sfo = s;
                    }
                    if sfo != e2.data {
                        staged.insert(j, sfo);
                    }
                }
            }
        }
        if !fits {
            log(&format!("  {}  SKIPPED: too big for the PS5 autosave file", slot));
            skipped.push(slot.clone());
            continue;
        }
        new.extend(staged);
        // the folder Garlic imports: the PS5's main copy (a sce_bu_ backup copy goes to the same slot), or the
        // backup copy if that is all this PS5 save has
        let folders: Vec<&str> = idxs.iter().map(|&i| parent(&entries[i].name)).collect();
        let is_bu = |f: &&str| f.rsplit('/').next().unwrap_or("").starts_with("sdimg_sce_bu_");
        let folder = folders.iter().find(|f| !is_bu(f)).or(folders.first()).copied().unwrap_or("").to_string();
        import.push((slot.clone(), folder, hdr.title.clone()));
        log(&format!("  {}  {}  {}  OK  (from {})", slot, when(hdr.timestamp), pad(&hdr.title, 32), desc));
        done += 1;
    }
    if done == 0 {
        return Err(Error::user("None of your Victory saves could be put into your PS5 save, so no zip was made."));
    }
    let untouched: Vec<String> = where_.keys().filter(|s| !xbox.contains_key(*s)).cloned().collect();
    if !untouched.is_empty() {
        log(&format!("\nKept as they were on your PS5 (no Victory save for them): {}", untouched.join(", ")));
    }

    let out = output_path(target, opts)?;
    let now = files::zip_now();
    // Only the save folders to import, from the PS5 save's own top folder (e.g. "PPSA38500").
    let top_in = parent(import.first().map(|x| x.1.as_str()).unwrap_or("")).to_string();
    let top = match top_in.rsplit('/').next() {
        Some(t) if !t.is_empty() => t.to_string(),
        _ => import.first().and_then(|(_, folder, _)| flat_template_title(&entries, folder))
            .unwrap_or_else(|| "PPSA38500".to_string()),
    };
    let inner = |name: &str| -> String {
        if top_in.is_empty() { name.to_string() } else { name.strip_prefix(&format!("{}/", top_in)).unwrap_or(name).to_string() }
    };
    // the files of one save folder, once each (some PS5 save zips hold every file twice)
    let folder_files = |f: &str| -> Vec<(String, bool, zip::CompressionMethod, zip::DateTime, &[u8])> {
        let mut seen = HashSet::new();
        let mut v = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            let name = e.name.trim_end_matches('/');
            if !(name == f || name.starts_with(&format!("{}/", f))) || !seen.insert(e.name.clone()) {
                continue;
            }
            let data: &[u8] = new.get(&i).map(|v| v.as_slice()).unwrap_or(&e.data);
            let method = if e.is_dir { zip::CompressionMethod::Stored } else { e.method };
            let mut n = inner(name);
            if e.is_dir {
                n.push('/');
            }
            v.push((n, e.is_dir, method, e.modified.unwrap_or(now), data));
        }
        v
    };
    let zip_name = |slot: &str, title: &str| -> String {
        if slot == AUTOSAVE {
            // the title starts with "(Autosave) " in the game's language: drop that part, the name already says it
            let t = title.trim();
            let t = if t.starts_with('(') { t.split_once(')').map(|x| x.1.trim()).filter(|x| !x.is_empty()).unwrap_or(t) } else { t };
            format!("Autosave - {}.zip", safe_name(t))
        } else {
            format!("{} - {}.zip", slot, safe_name(title))
        }
    };
    let shown: Vec<(String, String, String, String)> = import
        .iter()
        .map(|(s, f, t)| (s.clone(), f.rsplit('/').next().unwrap_or(f).to_string(), t.clone(), zip_name(s, t)))
        .collect();
    let text = how_to(opts, &top, &shown);
    let result = match opts.pack {
        Pack::AllInOne => {
            let mut list: Vec<(String, bool, zip::CompressionMethod, zip::DateTime, &[u8])> = Vec::new();
            list.push((format!("{}/", top), true, zip::CompressionMethod::Stored, now, &[]));
            for (_, f, _) in &import {
                for (n, d, m, w, data) in folder_files(f) {
                    list.push((format!("{}/{}", top, n), d, m, w, data));
                }
            }
            list.push((opts.how_to_name().to_string(), false, zip::CompressionMethod::Deflated, now, text.as_bytes()));
            files::write_zip(&out, &list)?;
            out.clone()
        }
        Pack::PerSave => {
            // a folder named like the zip would be, with one zip per save in it
            let dir = free_dir(&out.with_extension(""));
            std::fs::create_dir_all(&dir)?;
            for ((_, f, _), (_, _, _, zname)) in import.iter().zip(&shown) {
                files::write_zip(&dir.join(zname), &folder_files(f))?;
            }
            std::fs::write(dir.join(opts.how_to_name()), text.as_bytes())?;
            dir
        }
    };
    let extra = if skipped.is_empty() { String::new() } else { format!(", {} skipped: {}", skipped.len(), skipped.join(", ")) };
    log(&format!("\n{} save(s) converted{}.", done, extra));
    match (opts.console, opts.pack) {
        (Console::Jailbroken, Pack::AllInOne) => log(&format!("\nDone! Your zip for Garlic's IMPORT is:\n  {}\n", result.to_string_lossy())),
        (Console::Normal, Pack::AllInOne) => log(&format!("\nDone! Your zip for garlicsaves.com is:\n  {}\n", result.to_string_lossy())),
        (_, Pack::PerSave) => log(&format!("\nDone! Your saves, one zip each, are in:\n  {}\n", result.to_string_lossy())),
    }
    for (slot, folder, title, zname) in &shown {
        let name = if opts.pack == Pack::PerSave { zname } else { folder };
        log(&format!("  {}  ->  {}{}", name, title, if slot == AUTOSAVE { "  (autosave)" } else { "" }));
    }
    log("");
    Ok(Outcome { zip: result, converted: done, skipped })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, data: Vec<u8>) -> Entry {
        Entry { name: name.into(), is_dir: false, method: zip::CompressionMethod::Stored, modified: None, data }
    }

    fn asav(slot: &str, len: usize) -> Vec<u8> {
        let mut data = vec![0; len];
        data[..4].copy_from_slice(b"ASAV");
        asav::put_u32(&mut data, 4, 1);
        asav::put_u32(&mut data, 0x14, HDR as u32);
        data[0x128..0x128 + slot.len()].copy_from_slice(slot.as_bytes());
        let checksum = asav::header_checksum(&data);
        asav::put_u32(&mut data, 0x160, checksum);
        data
    }

    fn wrapped(name: &str, data: &[u8]) -> Vec<u8> {
        let mut wrapper = b"SLAYER1\0".to_vec();
        wrapper.extend(1u32.to_le_bytes());
        wrapper.extend((name.len() as u32).to_le_bytes());
        wrapper.extend(name.as_bytes());
        wrapper.extend((data.len() as u64).to_le_bytes());
        wrapper.extend(data);
        wrapper
    }

    #[test]
    fn discovers_wrapped_story_and_autosave_alongside_raw_save() {
        let story = asav("SARC0000", HDR);
        let auto = asav(AUTOSAVE, 2 * 1024 * 1024);
        let raw = asav("SARC0001", HDR);
        let entries = restore_wrapped_saves(vec![
            entry("sdimg_SAVEDATASARC0000/chives.dat", wrapped("SARC0000", &story)),
            entry("sdimg_SAVEDATASARC0000/SARC0000", b"JSAV".to_vec()),
            entry("sdimg_sce_sdmemory/memory.dat", b"JSAV".to_vec()),
            entry("sdimg_sce_sdmemory/chives.dat", wrapped("memory.dat", &auto)),
            entry("sdimg_SAVEDATASARC0001/SARC0001", raw.clone()),
            entry("sdimg_SAVEDATASARC0000/chives.json", br#"{"title_id":"PPSA12345"}"#.to_vec()),
        ]);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].data, story);
        assert_eq!(entries[1].data, auto);
        assert_eq!(entries[2].data, raw);
        let slots = ps5_slot_files(&entries);
        assert_eq!(slots["SARC0000"], [0]);
        assert_eq!(slots[AUTOSAVE], [1]);
        assert_eq!(slots["SARC0001"], [2]);
        assert_eq!(flat_template_title(&entries, "sdimg_SAVEDATASARC0000").as_deref(), Some("PPSA12345"));
    }

    #[test]
    fn rejects_truncated_and_mismatched_wrappers() {
        let data = asav("SARC0000", HDR);
        let mut truncated = wrapped("SARC0000", &data);
        truncated.pop();
        for sidecar in [truncated, wrapped("SARC0001", &data)] {
            let entries = restore_wrapped_saves(vec![
                entry("slot/SARC0000", b"JSAV".to_vec()),
                entry("slot/chives.dat", sidecar),
            ]);
            assert!(ps5_slot_files(&entries).is_empty());
        }
    }
}
