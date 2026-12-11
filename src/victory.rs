//! Victory's side: its fixed save layout (from Victory's save_share.rs), the slot files, and reading
//! this PC's Victory saves and profile.

use crate::asav::{joaat_signed, put_u32};
use crate::{Error, Log, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const TITLE_ID: &str = "7952987A";
pub const VICTORY_USER: &str = "0009000000000001"; // Victory's one player
pub const VICTORY_SCID: &str = "00000000-0000-0000-0000-00007952987a"; // GTA VI

pub fn zip_root() -> String {
    format!("saves/{}/{}/", VICTORY_USER, VICTORY_SCID)
}

pub fn fnv1a64(text: &str) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for c in text.bytes() {
        h = (h ^ c as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub fn slot_folder(name: &str) -> String {
    format!("{}~{:016x}", name, fnv1a64(name))
}

pub fn build_manifest(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for s in [name, name, "Save Game Data", "Save Game Header"] {
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }
    out
}

/// The 296-byte "Save Game Header" (file '1') for a slot whose data file ('0') is f0.
pub fn build_header_file(f0: &[u8]) -> Vec<u8> {
    let mut f1 = vec![0u8; 0x128];
    put_u32(&mut f1, 0x00, 6);
    put_u32(&mut f1, 0x04, f0.len() as u32);
    let h0 = joaat_signed(f0, 0);
    put_u32(&mut f1, 0x08, h0);
    f1[0x10..0x18].copy_from_slice(&f0[0x20..0x28]); // timestamp
    f1[0x18..0x1C].copy_from_slice(&f0[0x154..0x158]); // slot info
    f1[0x1C..0x20].copy_from_slice(&f0[0x18..0x1C]); // compressed size
    f1[0x20..0x24].copy_from_slice(&f0[0x1C..0x20]); // decompressed size
    f1[0x24..0x124].copy_from_slice(&f0[0x28..0x128]); // title (UTF-16)
    let mut h = 0u32;
    for (a, b) in [(0x10, 0x18), (0x24, 0x124), (0x18, 0x1C), (0x1C, 0x20), (0x20, 0x24), (0x08, 0x0C)] {
        h = joaat_signed(&f1[a..b], h);
    }
    put_u32(&mut f1, 0x0C, h);
    f1
}

/// The PC emulators this tool works with. All keep GTA VI's saves in the same Xbox layout
/// (<data>\7952987A\saves\<user>\<scid>\<Name>~<FNV-1a 64>\v<N>\{0, 1, manifest}) with the same files.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Emu {
    /// VIctory: imports a zip with F1 > IMPORT SAVE (paths start with "saves/")
    Victory,
    /// Mandy (Leonida launcher): Saves > Restore takes a zip whose paths start at the user folder
    Mandy,
    /// VODKA (skuza-oss/vodka): no save import, so saves are written into its save folder (after a backup)
    Vodka,
    /// LarpCity (larpcity/larp): like VODKA (VODKA uses LarpCity's save code), plus a "blobs" file per version
    LarpCity,
}

impl Emu {
    pub fn name(self) -> &'static str {
        match self {
            Emu::Victory => "Victory",
            Emu::Mandy => "Mandy",
            Emu::Vodka => "Vodka",
            Emu::LarpCity => "LarpCity",
        }
    }
    /// The name as people write it (in messages).
    pub fn display(self) -> &'static str {
        match self {
            Emu::Vodka => "VODKA",
            e => e.name(),
        }
    }
    /// True for the emulators with no save import: the saves go straight into their save folder.
    pub fn is_direct(self) -> bool {
        matches!(self, Emu::Vodka | Emu::LarpCity)
    }
    /// The emulator's program (checked so saves are never written while it runs), for the direct ones.
    pub fn exe(self) -> &'static str {
        match self {
            Emu::Vodka => "vodka.exe",
            Emu::LarpCity => "larp.exe",
            _ => "",
        }
    }
    /// Where its data folder usually is, for messages.
    pub fn data_hint(self) -> &'static str {
        match self {
            Emu::Vodka => "usually %APPDATA%\\app.skuza.vodka\\data",
            Emu::LarpCity => "the data folder in your Larp folder, next to series-s.cmd, or %LOCALAPPDATA%\\larp\\data",
            _ => "",
        }
    }
    /// The data folders (the ones holding 7952987A) to look in, for the direct emulators.
    pub fn data_dirs(self) -> Vec<PathBuf> {
        match self {
            Emu::Vodka => vodka_data_dirs(),
            Emu::LarpCity => larp_data_dirs(),
            _ => Vec::new(),
        }
    }
    /// The emulator's GTA VI save folder on this PC (…\saves\<user>\<scid>), or None.
    pub fn save_folder(self) -> Option<PathBuf> {
        match self {
            Emu::Victory => victory_save_folder(),
            Emu::Mandy => mandy_save_folder(),
            Emu::Vodka => vodka_save_folder(),
            Emu::LarpCity => saves_in(larp_data_dirs()),
        }
    }
}

/// LarpCity's data folders to look in, in order: a set LARP_DATA_DIR, larp.exe's default
/// %LOCALAPPDATA%\larp\data, then the packaged launchers' "Larp\data" in the usual places people unzip it.
pub fn larp_data_dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut out = Vec::new();
    if let Some(d) = env("LARP_DATA_DIR") {
        out.push(d);
    }
    if let Some(l) = env("LOCALAPPDATA") {
        out.push(l.join("larp").join("data"));
    }
    let mut places: Vec<PathBuf> = Vec::new();
    if let Some(u) = env("USERPROFILE") {
        for sub in ["Desktop", "Downloads", "Documents", "Games"] {
            places.push(u.join(sub));
        }
    }
    for p in ["C:\\Games", "D:\\Games", "E:\\Games", "C:\\", "D:\\", "E:\\"] {
        places.push(PathBuf::from(p));
    }
    for p in places {
        out.push(p.join("Larp").join("data"));
    }
    out
}

/// The first GTA VI save folder (…\saves\<user>\<scid>) under these data folders, or None.
fn saves_in(dirs: Vec<PathBuf>) -> Option<PathBuf> {
    dirs.into_iter()
        .map(|b| b.join(TITLE_ID).join("saves").join(VICTORY_USER).join(VICTORY_SCID))
        .find(|f| f.is_dir())
}

/// VODKA's data folders to look in, in order: a set LARP_DATA_DIR, the launcher's
/// %APPDATA%\app.skuza.vodka\data, then vodka.exe's own default %LOCALAPPDATA%\larp\data.
pub fn vodka_data_dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut out = Vec::new();
    if let Some(d) = env("LARP_DATA_DIR") {
        out.push(d);
    }
    if let Some(a) = env("APPDATA") {
        out.push(a.join("app.skuza.vodka").join("data"));
    }
    if let Some(l) = env("LOCALAPPDATA") {
        out.push(l.join("larp").join("data"));
    }
    out
}

/// VODKA's GTA VI save folder on this PC (…\saves\<user>\<scid>), or None.
pub fn vodka_save_folder() -> Option<PathBuf> {
    saves_in(vodka_data_dirs())
}

/// Mandy's GTA VI save folder on this PC, or None. A set LEONIDA_DATA_DIR (its "<data>\data") wins over the
/// default %LOCALAPPDATA%\Leonida\d3d12\data, like in Mandy's runtime.
pub fn mandy_save_folder() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if let Some(d) = env("LEONIDA_DATA_DIR") {
        d
    } else if let Some(l) = env("LOCALAPPDATA") {
        l.join("Leonida").join("d3d12").join("data")
    } else {
        return None;
    };
    let folder = base.join(TITLE_ID).join("saves").join(VICTORY_USER).join(VICTORY_SCID);
    folder.is_dir().then_some(folder)
}

/// The container folder (…\saves\<user>\<scid>) inside a chosen folder: the folder itself, or its saves
/// folder somewhere below (Victory's or Mandy's data folder, a "saves" folder, an unzipped export...).
pub fn find_save_folder(dir: &Path) -> Option<PathBuf> {
    let has_containers = |d: &Path| {
        std::fs::read_dir(d)
            .map(|rd| rd.flatten().any(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && e.file_name().to_string_lossy().contains('~')))
            .unwrap_or(false)
    };
    let tail = |d: &Path| d.join(VICTORY_USER).join(VICTORY_SCID);
    [
        dir.to_path_buf(),
        tail(dir),
        tail(&dir.join("saves")),
        tail(&dir.join(TITLE_ID).join("saves")),
        tail(&dir.join("data").join(TITLE_ID).join("saves")),
    ]
    .into_iter()
    .find(|d| d.is_dir() && has_containers(d))
}

/// Victory's GTA VI save folder on this PC, or None. A set VICTORY_DATA_DIR or VICTORY_HOME wins over
/// the default %LOCALAPPDATA%\victory, like in Victory itself.
pub fn victory_save_folder() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if let Some(d) = env("VICTORY_DATA_DIR") {
        d
    } else if let Some(h) = env("VICTORY_HOME") {
        h.join("data")
    } else if let Some(l) = env("LOCALAPPDATA") {
        l.join("victory").join("data")
    } else {
        return None;
    };
    let folder = base.join(TITLE_ID).join("saves").join(VICTORY_USER).join(VICTORY_SCID);
    folder.is_dir().then_some(folder)
}

/// One Victory save container: (folder name, version folder, file name -> bytes).
pub type Container = (String, String, BTreeMap<String, Vec<u8>>);

/// The newest complete, self-consistent version of one Victory save container, or None.
/// The game is often running while this runs, so Victory may be writing a save right now: an
/// unfinished newest version is retried for a moment, then the previous complete one is used.
pub fn read_container(folder: &Path, slot: &str) -> Option<(String, BTreeMap<String, Vec<u8>>)> {
    read_container_with(folder, slot, 4, std::time::Duration::from_millis(500))
}

pub fn read_container_with(folder: &Path, slot: &str, tries: usize, wait: std::time::Duration) -> Option<(String, BTreeMap<String, Vec<u8>>)> {
    let name = slot.split('~').next().unwrap_or(slot);
    let mut versions: Vec<(u64, String)> = std::fs::read_dir(folder.join(slot))
        .ok()?
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            let num = n.strip_prefix('v').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()?;
            Some((num, n))
        })
        .collect();
    versions.sort_by(|a, b| b.0.cmp(&a.0));
    for (i, (_, ver)) in versions.iter().enumerate() {
        let attempts = if i == 0 { tries } else { 1 };
        for attempt in 0..attempts {
            let d = folder.join(slot).join(ver);
            let mut files = BTreeMap::new();
            if let Ok(rd) = std::fs::read_dir(&d) {
                for e in rd.flatten() {
                    if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
                        if let Ok(b) = std::fs::read(e.path()) {
                            files.insert(e.file_name().to_string_lossy().to_string(), b);
                        }
                    }
                }
            }
            let good = match (files.get("0"), files.get("1"), files.get("manifest")) {
                (Some(f0), Some(f1), Some(m)) => f0.len() >= 0x170 && *f1 == build_header_file(f0) && *m == build_manifest(name),
                _ => false,
            };
            if good {
                return Some((ver.clone(), files));
            }
            if attempt + 1 < attempts {
                std::thread::sleep(wait);
            }
        }
    }
    None
}

/// Everything in this PC's Victory save that is not a story save, so the import keeps it.
/// Victory replaces the whole saves folder on import (it keeps only the game settings), so the
/// profile ('Player') and any other non-story container are carried over unchanged.
/// Reading them also proves that Victory still uses the slot layout this tool writes.
pub fn read_victory_profile(log: Log) -> Result<Vec<Container>> {
    read_profile(Emu::Victory, log)
}

/// The profile of the emulator the saves go to (see read_victory_profile).
pub fn read_profile(emu: Emu, log: Log) -> Result<Vec<Container>> {
    let who = emu.name();
    let Some(folder) = emu.save_folder() else {
        log(&format!("No {} saves found on this PC: the game makes a new profile after the import.", who));
        return Ok(Vec::new());
    };
    let mut slots: Vec<String> = std::fs::read_dir(&folder)?
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    slots.sort();
    let (mut keep, mut good, mut bad) = (Vec::new(), 0, Vec::new());
    for slot in slots {
        if !slot.contains('~') {
            continue;
        }
        let name = slot.split('~').next().unwrap().to_string();
        if name.starts_with("SettingsProfileSettings") {
            continue; // Victory keeps the game settings itself
        }
        let got = if slot == slot_folder(&name) { read_container(&folder, &slot) } else { None };
        match got {
            None => bad.push(slot),
            Some((ver, files)) => {
                good += 1;
                if !name.starts_with("SARC") {
                    keep.push((slot, ver, files)); // story saves are replaced by the PS5 ones
                }
            }
        }
    }
    if !bad.is_empty() && good == 0 {
        return Err(Error::user(format!(
            "{}'s saves use a layout this tool does not know ({}).\nStopping so nothing gets broken. Please open an issue on GitHub.",
            who,
            bad.join(", ")
        )));
    }
    let lost: Vec<String> = bad.iter().filter(|s| !s.starts_with("SARC")).map(|s| s.split('~').next().unwrap().to_string()).collect();
    if !lost.is_empty() {
        return Err(Error::user(format!(
            "Could not read your {} profile ({}) cleanly.\nIf the game is saving right now, wait a few seconds and try again.\nStopping so your profile isn't lost. If it keeps happening, please open an issue on GitHub.",
            who,
            lost.join(", ")
        )));
    }
    for s in &bad {
        log(&format!("note: your old {} save {} looks damaged; it is replaced by the import anyway.", who, s.split('~').next().unwrap()));
    }
    if keep.is_empty() {
        log(&format!("No {} profile found on this PC: the game makes a new one after the import.", who));
    } else {
        let list: Vec<String> = keep.iter().map(|(s, v, _)| format!("{} ({})", s.split('~').next().unwrap(), v)).collect();
        log(&format!("Keeping your {} profile: {}", who, list.join(", ")));
    }
    Ok(keep)
}
