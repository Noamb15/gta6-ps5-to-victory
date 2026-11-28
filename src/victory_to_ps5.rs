//! Victory (Xbox) save -> PS5 save. The opposite of ps5_to_victory.
//!
//! Give it your Victory saves (this PC's, or a zip from F1 > EXPORT SAVE) and your own decrypted PS5 save
//! (the zip from Garlic Save Manager) as the template: a PS5 save holds files only your PS5 account can
//! make. It writes a zip in the same layout as your PS5 save zip, with your Victory story saves in it.
//! Per story save it changes: the save file (main copy and the PS5's backup copy, SARCnnnn or memory.dat
//! for the autosave) and the title the PS5 shows (SUBTITLE in sce_sys/param.sfo). Nothing else.

use crate::asav::{self, HDR};
use crate::files::{self, free_name};
use crate::params;
use crate::ps5_to_victory::pad;
use crate::victory;
use crate::{Error, Log, Result};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

pub const OUT_NAME: &str = "Victory save for PS5 (decrypted).zip";
const AUTOSAVE: &str = "SARC0015"; // on PS5 it lives in sce_sdmemory/memory.dat

pub const NEXT_STEPS: &str = "Next: encrypt this zip back with your PS5 save tool (Garlic Save Manager), the same way you\ndecrypted it, and put it on your PS5. Keep a copy of your original PS5 save, just in case.";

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
    } else if names.iter().any(|n| n.starts_with("saves/") || n.contains("/saves/")) {
        Some("victory")
    } else {
        None
    }
}

/// {slot: (description, Xbox save bytes)} from this PC's Victory saves (source None) or a Victory export
/// zip / save folder.
pub fn read_victory_saves(source: Option<&Path>, log: Log) -> Result<BTreeMap<String, (String, Vec<u8>)>> {
    let mut found: BTreeMap<String, (String, Vec<u8>)> = BTreeMap::new();
    match source {
        None => {
            let folder = victory::victory_save_folder().ok_or_else(|| {
                Error::user("No Victory saves found on this PC.\nStart the game in Victory and save, or choose a zip from F1 > EXPORT SAVE.")
            })?;
            log(&format!("Reading this PC's Victory saves: {}", folder.to_string_lossy()));
            let mut slots: Vec<String> = std::fs::read_dir(&folder)?.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
            slots.sort();
            for slot in slots {
                if !slot.starts_with("SARC") || !slot.contains('~') {
                    continue;
                }
                let name = slot.split('~').next().unwrap().to_string();
                match victory::read_container(&folder, &slot) {
                    None => log(&format!("  note: {} could not be read cleanly (is the game saving right now?), skipped", name)),
                    Some((ver, files)) => {
                        found.insert(name.clone(), (format!("{}/{}", name, ver), files["0"].clone()));
                    }
                }
            }
        }
        Some(src) => {
            log(&format!("Reading Victory saves: {}", src.to_string_lossy()));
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
        return Ok(out);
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
    Ok(src.into_iter().map(|e| Entry { name: e.name, is_dir: e.is_dir, method: e.method, modified: e.modified, data: e.data }).collect())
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

pub fn output_path(target: &Path) -> Result<PathBuf> {
    if target.to_string_lossy().to_lowercase().ends_with(".zip") {
        return Ok(target.to_path_buf());
    }
    std::fs::create_dir_all(target)?;
    Ok(free_name(&target.join(OUT_NAME)))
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
pub fn run(ps5_template: &Path, source: Option<&Path>, target: &Path, log: Log) -> Result<Outcome> {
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
            "No PS5 GTA VI story saves were found in your PS5 save.\nChoose the zip from your PS5 save tool AFTER decrypting it (Garlic Save Manager).",
        ));
    }
    log(&format!("  it has these story save slots: {}\n", where_.keys().cloned().collect::<Vec<_>>().join(", ")));

    let mut new: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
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
                    if let Some(s) = set_sfo_string(&e2.data, "SUBTITLE", &hdr.title) {
                        staged.insert(j, s); // the title is only cosmetic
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
        log(&format!("  {}  {}  {}  OK  (from Victory {})", slot, when(hdr.timestamp), pad(&hdr.title, 32), desc));
        done += 1;
    }
    if done == 0 {
        return Err(Error::user("None of your Victory saves could be put into your PS5 save, so no zip was made."));
    }
    let untouched: Vec<String> = where_.keys().filter(|s| !xbox.contains_key(*s)).cloned().collect();
    if !untouched.is_empty() {
        log(&format!("\nKept as they were on your PS5 (no Victory save for them): {}", untouched.join(", ")));
    }

    let out = output_path(target)?;
    let now = files::zip_now();
    let mut written = HashSet::new(); // some PS5 save zips hold every file twice (identical copies): write each name once
    let mut list: Vec<(String, bool, zip::CompressionMethod, zip::DateTime, &[u8])> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if !written.insert(e.name.clone()) {
            continue;
        }
        let data: &[u8] = new.get(&i).map(|v| v.as_slice()).unwrap_or(&e.data);
        let method = if e.is_dir { zip::CompressionMethod::Stored } else { e.method };
        list.push((e.name.clone(), e.is_dir, method, e.modified.unwrap_or(now), data));
    }
    files::write_zip(&out, &list)?;
    let extra = if skipped.is_empty() { String::new() } else { format!(", {} skipped: {}", skipped.len(), skipped.join(", ")) };
    log(&format!("\n{} save(s) converted{}.", done, extra));
    log(&format!("\nDone! Your PS5 save (still decrypted) is:\n  {}\n", out.to_string_lossy()));
    Ok(Outcome { zip: out, converted: done, skipped })
}
