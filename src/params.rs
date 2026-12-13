//! The GTA VI save crypto values (AES key, counter, integrity-trailer states).
//!
//! They come from alfizari's GTA-6-Save-decrypt (gta6_save_tool.py). That file has no license, so it is
//! not copied into this repo: it is downloaded from one fixed commit, checked against this exact
//! SHA-256, kept in %LOCALAPPDATA%\gta6-ps5-to-victory, and the values are read from it.

use crate::{Error, Log, Result};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub const TOOL_URL: &str =
    "https://raw.githubusercontent.com/alfizari/GTA-6-Save-decrypt/ea3b8f4b83cd50c49c253016258994c5e912d7a9/gta6_save_tool.py";
pub const TOOL_SHA256: &str = "c3d68ab1112b276d2bb91ceab80ad757e29e5216860b111b9e23ed3574605be4";

#[derive(Clone, Debug)]
pub struct Params {
    pub key: [u8; 32],
    pub counter: [u8; 16],
    pub inner: [u32; 8],
    pub outer: [u32; 8],
}

pub fn tool_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("gta6-ps5-to-victory").join("gta6_save_tool.py")
}

fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{:02x}", b)).collect()
}

/// Loads (downloading once if needed) and checks gta6_save_tool.py, then reads the values from it.
pub fn load(log: Log) -> Result<Params> {
    let path = tool_path();
    let mut data = std::fs::read(&path).ok();
    if let Some(d) = &data {
        if sha256_hex(d) != TOOL_SHA256 {
            log("gta6_save_tool.py is not the expected version, downloading it again...");
            data = None;
        }
    }
    let data = match data {
        Some(d) => d,
        None => {
            log("Downloading gta6_save_tool.py (alfizari/GTA-6-Save-decrypt) ...");
            let d = download().map_err(|e| {
                Error::user(format!(
                    "Could not download gta6_save_tool.py ({}).\nCheck your internet connection, or download it yourself from:\n  {}\nand put it here:\n  {}",
                    e,
                    TOOL_URL,
                    crate::show_path(&path)
                ))
            })?;
            if sha256_hex(&d) != TOOL_SHA256 {
                return Err(Error::user("The downloaded gta6_save_tool.py does not match the reviewed version. Stopping."));
            }
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, &d);
            d
        }
    };
    parse(&String::from_utf8_lossy(&data))
}

/// On the website the page puts the file in place before this code runs (see site/convert.js).
#[cfg(target_family = "wasm")]
fn download() -> std::result::Result<Vec<u8>, String> {
    Err("the page could not load it".into())
}

#[cfg(not(target_family = "wasm"))]
fn download() -> std::result::Result<Vec<u8>, String> {
    let mut resp = ureq::get(TOOL_URL).call().map_err(|e| e.to_string())?;
    resp.body_mut().read_to_vec().map_err(|e| e.to_string())
}

/// Reads SAVE_KEY, INITIAL_COUNTER, INNER_STATE and OUTER_STATE from the (hash-checked) file text.
pub fn parse(text: &str) -> Result<Params> {
    let bad = |what: &str| Error::other(format!("gta6_save_tool.py: could not read {}", what));
    let hex_bytes = |name: &str, n: usize| -> Result<Vec<u8>> {
        let at = text.find(&format!("{} = bytes.fromhex(\"", name)).ok_or_else(|| bad(name))?;
        let start = at + name.len() + " = bytes.fromhex(\"".len();
        let end = text[start..].find('"').ok_or_else(|| bad(name))? + start;
        let h = &text[start..end];
        let v: Option<Vec<u8>> = (0..h.len()).step_by(2).map(|i| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok())).collect();
        v.filter(|v| v.len() == n).ok_or_else(|| bad(name))
    };
    let words = |name: &str| -> Result<[u32; 8]> {
        let at = text.find(&format!("{} = (", name)).ok_or_else(|| bad(name))?;
        let start = at + name.len() + " = (".len();
        let end = text[start..].find(')').ok_or_else(|| bad(name))? + start;
        let v: Option<Vec<u32>> = text[start..end]
            .split(',')
            .map(|w| w.trim())
            .filter(|w| !w.is_empty())
            .map(|w| w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")).and_then(|x| u32::from_str_radix(x, 16).ok()))
            .collect();
        v.and_then(|v| v.try_into().ok()).ok_or_else(|| bad(name))
    };
    Ok(Params {
        key: hex_bytes("SAVE_KEY", 32)?.try_into().unwrap(),
        counter: hex_bytes("INITIAL_COUNTER", 16)?.try_into().unwrap(),
        inner: words("INNER_STATE")?,
        outer: words("OUTER_STATE")?,
    })
}
