#!/usr/bin/env python3
"""
GTA VI: PS5 save  ->  Victory (Xbox) import zip

Give it your PS5 GTA VI save, already decrypted by a PS5 save tool (the zip from Garlic Save
Manager, a folder, or a single SARC file). It makes a zip for Victory's F1 menu > IMPORT SAVE.

Easiest: the app (PS5-save-to-Victory.exe), or put the save in 1-put-ps5-save-here and
double-click convert.bat.
Command line:
  python ps5_to_victory.py                            (uses the numbered folders)
  python ps5_to_victory.py <ps5 save> [where to save: a folder or a .zip name]

How it works (short):
  PS5 and Xbox story saves (SARC files) use the same game encryption key, so the encrypted save
  data is copied over unchanged. Only the Xbox-specific parts are rebuilt:
    - ASAV header version 1 (PS5) -> 2 (Xbox), plus the header checksum
    - the 32-byte integrity trailer at the end of the file
    - the per-slot "1" (save header) and "manifest" files Victory/Xbox expects
  Every converted save is decrypted again and checked against the original PS5 data before the
  zip is written. Your Victory profile (Player save) is added from this PC if it is found.
"""
import hashlib
import importlib.util
import io
import os
import struct
import sys
import time
import urllib.request
import zipfile

FROZEN = getattr(sys, "frozen", False)          # True when running as the .exe
HERE = os.path.dirname(sys.executable if FROZEN else os.path.abspath(__file__))

# The GTA VI save crypto (AES key, integrity trailer) comes from alfizari's GTA-6-Save-decrypt.
# It is downloaded from one fixed commit and checked against this exact SHA-256 before use.
TOOL_URL = ("https://raw.githubusercontent.com/alfizari/GTA-6-Save-decrypt/"
            "ea3b8f4b83cd50c49c253016258994c5e912d7a9/gta6_save_tool.py")
TOOL_SHA256 = "c3d68ab1112b276d2bb91ceab80ad757e29e5216860b111b9e23ed3574605be4"
if FROZEN:   # the .exe keeps the downloaded helper in %LOCALAPPDATA% (its own folder may be read-only)
    TOOL_PATH = os.path.join(os.environ.get("LOCALAPPDATA") or HERE, "gta6-ps5-to-victory", "gta6_save_tool.py")
else:
    TOOL_PATH = os.path.join(HERE, "third_party", "gta6_save_tool.py")

PS5_DIR = os.path.join(HERE, "1-put-ps5-save-here")
OUT_DIR = os.path.join(HERE, "2-your-import-file")

HDR = 0x170
M32 = 0xFFFFFFFF


class UserError(Exception):
    """A problem the user can fix; printed without a traceback."""


# ----------------------------------------------------------------------------------------------
# Third-party crypto helper
# ----------------------------------------------------------------------------------------------
def load_tool(log=print):
    data = None
    if os.path.isfile(TOOL_PATH):
        data = open(TOOL_PATH, "rb").read()
        if hashlib.sha256(data).hexdigest() != TOOL_SHA256:
            log("gta6_save_tool.py is not the expected version, downloading it again...")
            data = None
    if data is None:
        log("Downloading gta6_save_tool.py (alfizari/GTA-6-Save-decrypt) ...")
        try:
            with urllib.request.urlopen(TOOL_URL, timeout=60) as r:
                data = r.read()
        except Exception as e:
            raise UserError("Could not download gta6_save_tool.py (%s).\n"
                            "Check your internet connection, or download it yourself from:\n  %s\n"
                            "and put it in the 'third_party' folder." % (e, TOOL_URL))
        if hashlib.sha256(data).hexdigest() != TOOL_SHA256:
            raise UserError("The downloaded gta6_save_tool.py does not match the reviewed version. Stopping.")
        os.makedirs(os.path.dirname(TOOL_PATH), exist_ok=True)
        with open(TOOL_PATH, "wb") as f:
            f.write(data)
    spec = importlib.util.spec_from_file_location("gta6_save_tool", TOOL_PATH)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


# ----------------------------------------------------------------------------------------------
# Xbox slot wrapper ("1" save header, "manifest", folder name)
# ----------------------------------------------------------------------------------------------
def joaat(data, h=0):
    """Jenkins one-at-a-time hash over signed bytes."""
    for c in data:
        if c > 127:
            c -= 256
        h = (h + c) & M32
        h = (h + (h << 10)) & M32
        h ^= h >> 6
    h = (h + (h << 3)) & M32
    h ^= h >> 11
    h = (h + (h << 15)) & M32
    return h


def fnv1a64(text):
    h = 0xCBF29CE484222325
    for c in text.encode("ascii"):
        h = ((h ^ c) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def slot_folder(name):
    return "%s~%016x" % (name, fnv1a64(name))


def build_manifest(name):
    out = b""
    for s in (name, name, "Save Game Data", "Save Game Header"):
        b = s.encode("ascii")
        out += struct.pack("<I", len(b)) + b
    return out


def build_header_file(f0):
    """The 296-byte "Save Game Header" (file '1') for a slot whose data file ('0') is f0."""
    f1 = bytearray(0x128)
    struct.pack_into("<I", f1, 0x00, 6)
    struct.pack_into("<I", f1, 0x04, len(f0))
    struct.pack_into("<I", f1, 0x08, joaat(f0))
    f1[0x10:0x18] = f0[0x20:0x28]      # timestamp
    f1[0x18:0x1C] = f0[0x154:0x158]    # slot info
    f1[0x1C:0x20] = f0[0x18:0x1C]      # compressed size
    f1[0x20:0x24] = f0[0x1C:0x20]      # decompressed size
    f1[0x24:0x124] = f0[0x28:0x128]    # title (UTF-16)
    h = 0
    for a, b in ((0x10, 0x18), (0x24, 0x124), (0x18, 0x1C), (0x1C, 0x20), (0x20, 0x24), (0x08, 0x0C)):
        h = joaat(f1[a:b], h)
    struct.pack_into("<I", f1, 0x0C, h)
    return bytes(f1)


# ----------------------------------------------------------------------------------------------
# The conversion itself
# ----------------------------------------------------------------------------------------------
def convert_slot(tool, raw):
    """PS5 ASAV v1 story save -> Xbox ASAV v2 story save. Raises if any check fails."""
    hdr = tool.parse_header(raw)
    if hdr["version"] != 1 or hdr["flags"] != 0x180 or not hdr["checksum_ok"]:
        raise UserError("%s: not a PS5 story save this tool understands" % hdr.get("slot"))
    end = hdr["stored"]
    jsav_ps5, _, rep = tool.decrypt_save(raw, log=lambda m: None)
    if not rep["ok"]:
        raise UserError("%s: the PS5 save failed its own integrity checks (damaged?)" % hdr["slot"])

    h = bytearray(raw[:HDR])
    struct.pack_into("<I", h, 0x04, 2)                            # ASAV v2 = Xbox
    struct.pack_into("<I", h, 0x160, tool.header_checksum(bytes(h)))
    body = bytes(h) + raw[HDR:end - 32]                           # encrypted data, unchanged
    f0 = body + tool.save_tag(body)                               # new integrity trailer

    jsav_xbox, _, rep2 = tool.decrypt_save(f0, log=lambda m: None)
    if not (rep2["ok"] and rep2["tag_ok"] and rep2["header"]["version"] == 2 and jsav_xbox == jsav_ps5):
        raise RuntimeError("%s: converted save failed verification" % hdr["slot"])
    return f0, hdr


# ----------------------------------------------------------------------------------------------
# Input readers
# ----------------------------------------------------------------------------------------------
def iter_zip(name, data):
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        for info in z.infolist():
            if info.is_dir():
                continue
            inner = z.read(info)
            if info.filename.lower().endswith(".zip") and zipfile.is_zipfile(io.BytesIO(inner)):
                for item in iter_zip(name + "!" + info.filename, inner):   # zip inside a zip
                    yield item
            else:
                yield name + "!" + info.filename, inner


def iter_files(path):
    """Yield (name, bytes) for every file in a folder, zip (also zips inside zips), or single file."""
    if os.path.isdir(path):
        for root, _, files in os.walk(path):
            for fn in sorted(files):
                for item in iter_files(os.path.join(root, fn)):
                    yield item
    elif os.path.isfile(path):
        with open(path, "rb") as f:
            data = f.read()
        if path.lower().endswith(".zip") and zipfile.is_zipfile(io.BytesIO(data)):
            for item in iter_zip(path, data):
                yield item
        else:
            yield path, data
    else:
        raise UserError("Not found: %s" % path)


def read_ps5_saves(tool, path):
    """Find every PS5 story save, wherever it is:
      - manual saves:  sdimg_SAVEDATASARCnnnn/SARCnnnn
      - the autosave:  sdimg_sce_sdmemory/memory.dat  (a 2 MB file; the save is at its start)
      - backup copies: sdimg_sce_bu_* (used only if the main copy is missing or damaged)
    The slot name (SARC0000, SARC0015, ...) is read from inside each save, so any number of
    slots works. Returns ({slot name: [(label, raw), ...]} with the best copy first, [notes]).
    Notes explain files that look like GTA VI saves but can't be used, so nothing is ignored silently."""
    found, notes = {}, []
    for name, data in iter_files(path):
        short = name.replace("\\", "/").split("/")[-1].split("!")[-1]
        if data[:4] == b"JSAV" or data.lstrip(b"\xef\xbb\xbf \r\n\t")[:19] == b'{"CodeSaveBlocks":[':
            notes.append("%s is save data that was already fully decrypted (JSAV/JSON). This tool needs the\n"
                         "    zip straight from your PS5 save tool (for example Garlic Save Manager)." % short)
            continue
        if data[:4] != b"ASAV" or len(data) < HDR:
            continue
        try:
            hdr = tool.parse_header(data)
        except Exception:
            continue
        if not hdr["slot"].startswith("SARC"):
            continue                                          # Player / settings files: not needed
        if hdr["version"] == 2:
            notes.append("%s (%s) is already an Xbox/Victory save, not a PS5 save." % (short, hdr["slot"]))
            continue
        if hdr["version"] != 1:
            notes.append("%s (%s) uses save format version %d, which this tool does not know yet\n"
                         "    (maybe a newer game update). Please open an issue on GitHub."
                         % (short, hdr["slot"], hdr["version"]))
            continue
        if hdr["flags"] != 0x180:
            notes.append("%s (%s) has unusual save flags 0x%X, which this tool does not know.\n"
                         "    Please open an issue on GitHub." % (short, hdr["slot"], hdr["flags"]))
            continue
        norm = name.replace("\\", "/")
        is_backup = "sce_bu" in norm                         # PS5 backup copies live in sdimg_sce_bu_*
        label = norm.split("/")[-1].split("!")[-1] + (" (PS5 backup copy)" if is_backup else "")
        found.setdefault(hdr["slot"], []).append(((not is_backup, hdr["timestamp"]), label, data))
    for slot in found:
        found[slot].sort(key=lambda c: c[0], reverse=True)   # main copy first, then newest
    notes = sorted(set(notes))
    if not found and notes:
        raise UserError("No PS5 story saves this tool can use were found in:\n  %s\n\n- %s"
                        % (path, "\n- ".join(notes)))
    if not found:
        raise UserError(
            "No PS5 GTA VI story saves (SARC files) were found in:\n  %s\n\n"
            "Make sure it is the save AFTER decrypting it with a PS5 save tool\n"
            "(for example Garlic Save Manager). You should see folders like\n"
            "'sdimg_SAVEDATASARC0000' with a file called 'SARC0000' inside." % path)
    return {slot: [(label, data) for _, label, data in found[slot]] for slot in sorted(found)}, notes


# ----------------------------------------------------------------------------------------------
# Victory's save layout. These names are fixed in Victory's own code (save_share.rs).
# ----------------------------------------------------------------------------------------------
TITLE_ID = "7952987A"
VICTORY_USER = "0009000000000001"                       # Victory's one player
VICTORY_SCID = "00000000-0000-0000-0000-00007952987a"   # GTA VI
ZIP_ROOT = "saves/%s/%s/" % (VICTORY_USER, VICTORY_SCID)
OUT_NAME = "PS5 save for Victory import.zip"


def victory_save_folder():
    """Victory's GTA VI save folder on this PC, or None. A set VICTORY_DATA_DIR or VICTORY_HOME
    wins over the default %LOCALAPPDATA%\\victory, like in Victory itself."""
    if os.environ.get("VICTORY_DATA_DIR"):
        base = os.environ["VICTORY_DATA_DIR"]
    elif os.environ.get("VICTORY_HOME"):
        base = os.path.join(os.environ["VICTORY_HOME"], "data")
    elif os.environ.get("LOCALAPPDATA"):
        base = os.path.join(os.environ["LOCALAPPDATA"], "victory", "data")
    else:
        return None
    folder = os.path.join(base, TITLE_ID, "saves", VICTORY_USER, VICTORY_SCID)
    return folder if os.path.isdir(folder) else None


def read_container(folder, slot, tries=4, wait=0.5):
    """The newest complete, self-consistent version of one Victory save container, as
    (version folder, {file name: bytes}), or None.
    The game is often running while this tool runs, so Victory may be writing a save right now:
    an unfinished newest version is retried for a moment, then the previous complete one is used."""
    name = slot.split("~")[0]
    versions = sorted((v for v in os.listdir(os.path.join(folder, slot)) if v[:1] == "v" and v[1:].isdigit()),
                      key=lambda v: int(v[1:]), reverse=True)
    for i, ver in enumerate(versions):
        attempts = tries if i == 0 else 1
        for attempt in range(attempts):
            d = os.path.join(folder, slot, ver)
            try:
                files = {fn: open(os.path.join(d, fn), "rb").read()
                         for fn in sorted(os.listdir(d)) if os.path.isfile(os.path.join(d, fn))}
            except OSError:
                files = {}
            if (all(k in files for k in ("0", "1", "manifest")) and files["1"] == build_header_file(files["0"])
                    and files["manifest"] == build_manifest(name)):
                return ver, files
            if attempt < attempts - 1:
                time.sleep(wait)
    return None


def read_victory_profile(log=print):
    """Everything in this PC's Victory save that is not a story save, so the import keeps it.
    Victory replaces the whole saves folder on import (it keeps only the game settings), so the
    profile ('Player') and any other non-story container are carried over unchanged.
    Reading them also proves that Victory still uses the slot layout this tool writes.
    Returns [(folder name, version folder, {file name: bytes}), ...]."""
    folder = victory_save_folder()
    if not folder:
        log("No Victory saves found on this PC: the game makes a new profile after the import.")
        return []
    keep, good, bad = [], 0, []
    for slot in sorted(os.listdir(folder)):
        if "~" not in slot or not os.path.isdir(os.path.join(folder, slot)):
            continue
        name = slot.split("~")[0]
        if name.startswith("SettingsProfileSettings"):
            continue                                  # Victory keeps the game settings itself
        got = read_container(folder, slot) if slot == slot_folder(name) else None
        if got is None:
            bad.append(slot)
            continue
        good += 1
        if not name.startswith("SARC"):               # story saves are replaced by the PS5 ones
            keep.append((slot, got[0], got[1]))
    if bad and not good:
        raise UserError("Victory's saves use a layout this tool does not know (%s).\n"
                        "Stopping so nothing gets broken. Please open an issue on GitHub." % ", ".join(bad))
    lost = [s for s in bad if not s.startswith("SARC")]
    if lost:
        raise UserError("Could not read your Victory profile (%s) cleanly.\n"
                        "If the game is saving right now, wait a few seconds and try again.\n"
                        "Stopping so your profile isn't lost. If it keeps happening, please open an issue on GitHub."
                        % ", ".join(s.split("~")[0] for s in lost))
    for s in bad:
        log("note: your old Victory save %s looks damaged; it is replaced by the import anyway." % s.split("~")[0])
    if keep:
        log("Keeping your Victory profile: %s" % ", ".join("%s (%s)" % (s.split("~")[0], v) for s, v, _ in keep))
    else:
        log("No Victory profile found on this PC: the game makes a new one after the import.")
    return keep


# ----------------------------------------------------------------------------------------------
# Output
# ----------------------------------------------------------------------------------------------
def write_import_zip(out_path, slots, keep=()):
    """The zip Victory's F1 > IMPORT SAVE reads: saves/<player>/<title>/<slot>/v1/{0,1,manifest}.
    No 'storage' folder, so Victory keeps the player's own."""
    files = []
    for slot, ver, data in keep:                   # Victory profile, unchanged
        files += [("%s%s/%s/%s" % (ZIP_ROOT, slot, ver, fn), data[fn]) for fn in sorted(data)]
    for name, f0 in slots:
        base = "%s%s/v1/" % (ZIP_ROOT, slot_folder(name))
        files += [(base + "0", f0), (base + "1", build_header_file(f0)), (base + "manifest", build_manifest(name))]
    dirs = sorted({"/".join(p.split("/")[:i]) + "/" for p, _ in files for i in range(1, p.count("/") + 1)})
    when = time.localtime()[:6]
    part = out_path + ".part"            # Victory lists only .zip files, so it never sees a half-written one
    with zipfile.ZipFile(part, "w", zipfile.ZIP_DEFLATED) as z:
        for d in dirs:
            z.writestr(zipfile.ZipInfo(d, when), b"")
        for p, data in files:
            z.writestr(zipfile.ZipInfo(p, when), data, zipfile.ZIP_DEFLATED)
    os.replace(part, out_path)


def output_path(target):
    """target: a folder (the game's Saves folder, or the game folder itself) or a .zip file name."""
    if target.lower().endswith(".zip"):
        return target
    if os.path.isfile(os.path.join(target, "game_scarlett_master.exe")):
        target = os.path.join(target, "Saves")        # the game folder was chosen: use its Saves folder
    os.makedirs(target, exist_ok=True)
    return free_name(os.path.join(target, OUT_NAME))


def pick_single(folder, what):
    items = [os.path.join(folder, f) for f in os.listdir(folder)
             if f.lower() != "readme.txt" and not f.startswith(".")] if os.path.isdir(folder) else []
    if not items:
        raise UserError("Nothing found in '%s'.\nPut %s there first." % (os.path.basename(folder), what))
    return folder if len(items) > 1 else items[0]


def free_name(path):
    if not os.path.exists(path):
        return path
    stem, ext = os.path.splitext(path)
    n = 2
    while os.path.exists("%s (%d)%s" % (stem, n, ext)):
        n += 1
    return "%s (%d)%s" % (stem, n, ext)


NEXT_STEPS = ("Next: make sure this zip is in the Saves folder next to your game (where Victory puts its\n"
              "export zips). In the game press F1 > IMPORT SAVE, pick it, and restart the game.")


def main(argv):
    try:   # mission names can be in any language; never crash a console that can't show them
        sys.stdout.reconfigure(errors="replace")
    except Exception:
        pass
    print("GTA VI  PS5 save -> Victory import zip\n")
    if len(argv) in (2, 3):
        ps5_path = argv[1]
        target = argv[2] if len(argv) == 3 else os.getcwd()
    elif len(argv) == 1:
        ps5_path = pick_single(PS5_DIR, "your decrypted PS5 save (the zip from Garlic Save Manager)")
        target = OUT_DIR
    else:
        print(__doc__)
        return 2
    run(ps5_path, target)
    print(NEXT_STEPS)
    return 0


def run(ps5_path, target, log=print):
    """The whole conversion. Used by the command line, convert.bat and the .exe.
    target: where to save (a folder, or a .zip name). Returns (zip path, saves converted, skipped)."""
    tool = load_tool(log)

    log("Reading PS5 save: %s" % ps5_path)
    ps5, notes = read_ps5_saves(tool, ps5_path)
    log("  found %d story save(s)" % len(ps5))
    for n in notes:
        log("  note: " + n)
    log("")

    slots, skipped = [], []
    log("Converting:")
    for name, candidates in ps5.items():
        for label, raw in candidates:
            try:
                f0, hdr = convert_slot(tool, raw)
            except Exception as e:
                log("  %s  copy '%s' is damaged (%s), trying the next copy..." % (name, label, e))
                continue
            when = time.strftime("%Y-%m-%d %H:%M", time.localtime(hdr["timestamp"]))
            log("  %s  %s  %-32s  OK  (from %s)" % (name, when, hdr["title"], label))
            slots.append((name, f0))
            break
        else:
            log("  %s  SKIPPED: no undamaged copy of this save was found" % name)
            skipped.append(name)
    if not slots:
        raise UserError("None of the PS5 saves could be converted, so no zip was made.\n\n"
                        "If your saves are not damaged, they may come from a game region or update this tool\n"
                        "does not support yet. Please open an issue on GitHub with the messages above.")
    if skipped:
        log("\nNote: if a save was skipped but works on your PS5, please open an issue on GitHub.")
    log("")

    keep = read_victory_profile(log)
    out_path = output_path(target)
    write_import_zip(out_path, slots, keep)
    log("\n%d save(s) converted%s." % (len(slots), ", %d skipped: %s" % (len(skipped), ", ".join(skipped))
                                          if skipped else ""))
    log("\nDone! Your import file is:\n  %s\n" % out_path)
    return out_path, len(slots), skipped


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except UserError as e:
        print("\nERROR: %s" % e)
        sys.exit(1)
