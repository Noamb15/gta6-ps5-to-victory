//! Reading inputs: a folder, a zip (also zips inside zips), or a single file.

use crate::{Error, Result};
use std::io::{Cursor, Read};
use std::path::Path;

pub fn is_zip(data: &[u8]) -> bool {
    zip::ZipArchive::new(Cursor::new(data)).is_ok()
}

/// One zip entry, with what is needed to write it again the same way.
pub struct ZipEntry {
    pub name: String,
    pub is_dir: bool,
    pub method: zip::CompressionMethod,
    pub modified: Option<zip::DateTime>,
    pub data: Vec<u8>,
}

pub fn read_zip(data: &[u8]) -> Result<Vec<ZipEntry>> {
    let mut z = zip::ZipArchive::new(Cursor::new(data))?;
    let mut out = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let mut f = z.by_index(i)?;
        let mut buf = Vec::new();
        if !f.is_dir() {
            f.read_to_end(&mut buf)?;
        }
        out.push(ZipEntry {
            name: f.name()?.to_string(),
            is_dir: f.is_dir(),
            method: f.compression(),
            modified: f.last_modified(),
            data: buf,
        });
    }
    Ok(out)
}

fn walk_zip(name: &str, data: &[u8], out: &mut Vec<(String, Vec<u8>)>) -> Result<()> {
    for e in read_zip(data)? {
        if e.is_dir {
            continue;
        }
        let inner_name = format!("{}!{}", name, e.name);
        if e.name.to_lowercase().ends_with(".zip") && is_zip(&e.data) {
            walk_zip(&inner_name, &e.data, out)?; // zip inside a zip
        } else {
            out.push((inner_name, e.data));
        }
    }
    Ok(())
}

fn walk(path: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<()> {
    if path.is_dir() {
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        for e in std::fs::read_dir(path)? {
            let e = e?;
            if e.file_type()?.is_dir() {
                dirs.push(e.path());
            } else {
                files.push(e.path());
            }
        }
        files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
        for f in files {
            walk(&f, out)?;
        }
        for d in dirs {
            walk(&d, out)?;
        }
    } else {
        let data = std::fs::read(path)?;
        let name = path.to_string_lossy().to_string();
        if name.to_lowercase().ends_with(".zip") && is_zip(&data) {
            walk_zip(&name, &data, out)?;
        } else {
            out.push((name, data));
        }
    }
    Ok(())
}

/// (name, bytes) for every file in a folder, zip (also zips inside zips), or single file.
pub fn iter_files(path: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    if !path.exists() {
        return Err(Error::user(format!("Not found: {}", path.to_string_lossy())));
    }
    let mut out = Vec::new();
    walk(path, &mut out)?;
    Ok(out)
}

/// The last part of an entry name ("…/sdimg_SAVEDATASARC0000/SARC0000" -> "SARC0000").
pub fn short_name(name: &str) -> String {
    let n = name.replace('\\', "/");
    let last = n.rsplit('/').next().unwrap_or(&n);
    last.rsplit('!').next().unwrap_or(last).to_string()
}

/// A free file name: "name.zip", else "name (2).zip", "name (3).zip", ...
pub fn free_name(path: &Path) -> std::path::PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = path.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    let dir = path.parent().unwrap_or(Path::new(""));
    let mut n = 2;
    loop {
        let p = dir.join(format!("{} ({}){}", stem, n, ext));
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

/// The current time for zip entries (local time).
pub fn zip_now() -> zip::DateTime {
    use chrono::{Datelike, Timelike};
    let t = chrono::Local::now();
    zip::DateTime::from_date_and_time(t.year() as u16, t.month() as u8, t.day() as u8, t.hour() as u8, t.minute() as u8, t.second() as u8)
        .unwrap_or_default()
}

/// Writes `entries` (name, is_dir, method, modified, data) to `out` through a ".part" file, so no other
/// program ever sees a half-written zip.
pub fn write_zip(out: &Path, entries: &[(String, bool, zip::CompressionMethod, zip::DateTime, &[u8])]) -> Result<()> {
    use std::io::Write;
    let part = std::path::PathBuf::from(format!("{}.part", out.to_string_lossy()));
    {
        let f = std::fs::File::create(&part)?;
        let mut z = zip::ZipWriter::new(std::io::BufWriter::new(f));
        for (name, is_dir, method, when, data) in entries {
            let opts = zip::write::SimpleFileOptions::default().compression_method(*method).last_modified_time(*when);
            if *is_dir {
                z.add_directory(name.trim_end_matches('/'), opts)?;
            } else {
                z.start_file(name.as_str(), opts)?;
                z.write_all(data)?;
            }
        }
        z.finish()?.flush()?;
    }
    std::fs::rename(&part, out)?;
    Ok(())
}
