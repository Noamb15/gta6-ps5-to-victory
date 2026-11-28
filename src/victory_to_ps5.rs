//! Victory (Xbox) save -> PS5 save. The opposite of ps5_to_victory.
//!
//! Give it your Victory saves (this PC's, or a zip from F1 > EXPORT SAVE) and your own decrypted PS5 save
//! (the zip from Garlic Save Manager) as the template: a PS5 save holds files only your PS5 account can
//! make. It writes a zip with only the save folders Garlic Save Manager's IMPORT needs: one per story save
//! (the PS5's main copy, not its sce_bu_ backup copy), plus "HOW TO IMPORT INTO GARLIC.txt".
//! Per story save it changes: the save file (SARCnnnn, or memory.dat for the autosave) and what the PS5
//! load menu shows (SUBTITLE and SAVEDATA_LIST_PARAM in sce_sys/param.sfo). Nothing else.

use crate::asav::{self, HDR};
use crate::files::{self, free_name};
use crate::params;
use crate::ps5_to_victory::pad;
use crate::victory;
use crate::{Error, Log, Result};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

pub const OUT_NAME: &str = "Victory save for PS5 (Garlic import).zip";
pub const HOW_TO: &str = "HOW TO IMPORT INTO GARLIC.txt";
const AUTOSAVE: &str = "SARC0015"; // on PS5 it lives in sce_sdmemory/memory.dat

pub const NEXT_STEPS: &str = "Next: unzip it and open the folder inside (PPSA38500). Select ALL the folders in it (Ctrl+A)\nand drag them together onto Garlic Save Manager's IMPORT page (not the PPSA38500 folder itself).\nThe zip also has \"HOW TO IMPORT INTO GARLIC.txt\", which says which save each folder is.\nKeep a copy of your original PS5 save, just in case.";

/// The steps in HOW TO IMPORT INTO GARLIC.txt, with the folders this zip holds: (slot, folder, title).
fn how_to(top: &str, import: &[(String, String, String)]) -> String {
    let mut t = String::new();
    t.push_str("GTA VI: your Victory saves, ready to import into your PS5 with Garlic Save Manager\r\n");
    t.push_str("==================================================================================\r\n\r\n");
    t.push_str("Before you start: keep a copy of your original PS5 save (the zip Garlic gave you when you decrypted it).\r\n\r\n");
    t.push_str(&format!("1. Unzip this zip and open the \"{}\" folder inside it.\r\n", top));
    t.push_str(&format!("2. Select ALL {} folder(s) in it (click one, then press Ctrl+A).\r\n", import.len()));
    t.push_str("3. In Garlic Save Manager, open the IMPORT tab and drag the selected folders onto it, all together.\r\n");
    t.push_str("   Garlic imports each folder as its own save and replaces that slot on your PS5.\r\n");
    t.push_str(&format!("   Do NOT drag the \"{}\" folder itself: Garlic would say \"Folder must contain one sce_sys/param.sfo\".\r\n", top));
    t.push_str("4. Start the game and load your save.\r\n\r\n");
    t.push_str("What each folder is:\r\n");
    for (slot, folder, title) in import {
        let what = if slot == AUTOSAVE { "autosave" } else { "story save" };
        t.push_str(&format!("  {}  ->  {} ({}, {})\r\n", folder, title, what, slot));
    }
    t.push_str("\r\nNot in this zip, on purpose (they stay as they are on your PS5, and you don't need to import them):\r\n");
    t.push_str("  sdimg_SAVEDATAPlayer                   your PS5 profile, not story progress. Victory's profile is laid out\r\n");
    t.push_str("                                         differently (the PS5 one has extra PS5-only fields), so your PS5 keeps its own.\r\n");
    t.push_str("  sdimg_SAVEDATASettingsProfileSettings  your PS5 game settings. Victory has no such save (it uses settings.xml).\r\n");
    t.push_str("  sdimg_SAVEDATA00                       an empty save the game makes: just a name, with no save data in it.\r\n");
    t.push_str("  sdimg_sce_bu_...                       the PS5's backup copies. They point at the same slots as the folders above.\r\n");
    t.push_str("  any slot Victory has no save for.\r\n");
    t.push_str("\r\nMade with https://github.com/Noamb15/gta6-ps5-to-victory\r\n");
    t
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
    // Only the folders to import, all in one top folder (the PS5 save's own, e.g. "PPSA38500"), so that
    // "select all in it and drag" is exactly right.
    let top_in = parent(import.first().map(|x| x.1.as_str()).unwrap_or("")).to_string();
    let top = match top_in.rsplit('/').next() {
        Some(t) if !t.is_empty() => t.to_string(),
        _ => "PPSA38500".to_string(),
    };
    let rename = |name: &str| -> String {
        let rest = if top_in.is_empty() { name } else { name.strip_prefix(&format!("{}/", top_in)).unwrap_or(name) };
        format!("{}/{}", top, rest)
    };
    let mut written = HashSet::new(); // some PS5 save zips hold every file twice (identical copies): write each name once
    let mut list: Vec<(String, bool, zip::CompressionMethod, zip::DateTime, &[u8])> = Vec::new();
    list.push((format!("{}/", top), true, zip::CompressionMethod::Stored, now, &[]));
    for (i, e) in entries.iter().enumerate() {
        let name = e.name.trim_end_matches('/');
        let wanted = import.iter().any(|(_, f, _)| name == f || name.starts_with(&format!("{}/", f)));
        if !wanted || !written.insert(e.name.clone()) {
            continue;
        }
        let data: &[u8] = new.get(&i).map(|v| v.as_slice()).unwrap_or(&e.data);
        let method = if e.is_dir { zip::CompressionMethod::Stored } else { e.method };
        let mut n = rename(name);
        if e.is_dir {
            n.push('/');
        }
        list.push((n, e.is_dir, method, e.modified.unwrap_or(now), data));
    }
    let shown: Vec<(String, String, String)> =
        import.iter().map(|(s, f, t)| (s.clone(), f.rsplit('/').next().unwrap_or(f).to_string(), t.clone())).collect();
    let text = how_to(&top, &shown);
    list.push((HOW_TO.to_string(), false, zip::CompressionMethod::Deflated, now, text.as_bytes()));
    files::write_zip(&out, &list)?;
    let extra = if skipped.is_empty() { String::new() } else { format!(", {} skipped: {}", skipped.len(), skipped.join(", ")) };
    log(&format!("\n{} save(s) converted{}.", done, extra));
    log(&format!("\nDone! Your zip for Garlic's IMPORT is:\n  {}\n", out.to_string_lossy()));
    log(&format!("It holds only the {} save folder(s) to import, in its \"{}\" folder:", shown.len(), top));
    for (slot, folder, title) in &shown {
        log(&format!("  {}  ->  {}{}", folder, title, if slot == AUTOSAVE { "  (autosave)" } else { "" }));
    }
    log("");
    Ok(Outcome { zip: out, converted: done, skipped })
}
