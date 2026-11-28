#!/usr/bin/env python3
"""
GTA VI: PS5 save  ->  Victory (Xbox) import zip

Give it:
  1. your PS5 GTA VI save, already decrypted by a PS5 save tool (zip, folder or single SARC file)
  2. one save export zip made by Victory's "Export" button (used for your Victory profile + settings)

It gives you:
  a zip you can import with Victory's "Import" button.

Easiest way: put the files in the numbered folders and double-click convert.bat.
Command line:
  python ps5_to_victory.py                                  (uses the numbered folders)
  python ps5_to_victory.py <ps5 save> <victory export.zip> [output.zip]

How it works (short):
  PS5 and Xbox story saves (SARC files) use the same game encryption key, so the encrypted save
  data is copied over unchanged. Only the Xbox-specific parts are rebuilt:
    - ASAV header version 1 (PS5) -> 2 (Xbox), plus the header checksum
    - the 32-byte integrity trailer at the end of the file
    - the per-slot "1" (save header) and "manifest" files Victory/Xbox expects
  Every converted save is decrypted again and checked against the original PS5 data before the
  zip is written.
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
EXPORT_DIR = os.path.join(HERE, "2-put-victory-export-here")
OUT_DIR = os.path.join(HERE, "3-your-import-file")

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


def read_victory_export(path):
    if not zipfile.is_zipfile(path):
        raise UserError("This is not a zip file: %s\nUse the zip made by Victory's F1 menu > EXPORT SAVE." % path)
    with zipfile.ZipFile(path) as z:
        entries = [(i, b"" if i.is_dir() else z.read(i)) for i in z.infolist()]
    root = None
    for info, _ in entries:
        parts = info.filename.split("/")
        if len(parts) >= 4 and parts[0] == "saves" and "~" in parts[3]:
            root = "/".join(parts[:3]) + "/"
            break
    if root is None:
        raise UserError("This zip does not look like a Victory save export (no saves/... folder):\n  %s" % path)
    return root, entries


def check_export_format(root, entries):
    """Rebuild the '1' and 'manifest' files of every slot in the export and compare. This makes sure
    Victory still uses the save layout this tool writes."""
    files = {i.filename: d for i, d in entries if not i.is_dir()}
    checked = 0
    for fn, data in files.items():
        if fn.startswith(root) and fn.endswith("/0"):
            folder = fn[len(root):].split("/")[0]
            name = folder.split("~")[0]
            base = fn[:-1]
            if folder != slot_folder(name):
                raise UserError("Unexpected slot folder name in the Victory export: %s" % folder)
            if files.get(base + "1") != build_header_file(data) or files.get(base + "manifest") != build_manifest(name):
                raise UserError("The Victory export uses a save layout this tool does not know (%s).\n"
                                "Stopping so nothing gets broken." % folder)
            checked += 1
    if checked == 0:
        raise UserError("The Victory export has no saves in it. Start the game once, save, and export again.")
    return checked


# ----------------------------------------------------------------------------------------------
# Output
# ----------------------------------------------------------------------------------------------
def write_import_zip(out_path, root, export_entries, slots):
    written = set()
    with zipfile.ZipFile(out_path, "w", zipfile.ZIP_DEFLATED) as z:
        def add_dirs(path):
            parts = path.rstrip("/").split("/")
            for n in range(1, len(parts) + (1 if path.endswith("/") else 0)):
                d = "/".join(parts[:n]) + "/"
                if d not in written:
                    z.writestr(zipfile.ZipInfo(d, time.localtime()[:6]), b"")
                    written.add(d)

        for info, data in export_entries:
            rel = info.filename
            if rel.startswith(root) and rel[len(root):].startswith("SARC"):
                continue                     # drop the Victory story saves, the PS5 ones replace them
            if info.is_dir():
                add_dirs(rel)
                continue
            if "/" in rel:
                add_dirs(rel.rsplit("/", 1)[0] + "/")
            z.writestr(info, data, zipfile.ZIP_DEFLATED)
            written.add(rel)
        for name, f0 in slots:
            base = root + slot_folder(name) + "/v1/"
            add_dirs(base)
            for fn, data in (("0", f0), ("1", build_header_file(f0)), ("manifest", build_manifest(name))):
                z.writestr(zipfile.ZipInfo(base + fn, time.localtime()[:6]), data, zipfile.ZIP_DEFLATED)


def pick_single(folder, what, zip_only=False):
    items = [os.path.join(folder, f) for f in os.listdir(folder)
             if f.lower() != "readme.txt" and not f.startswith(".")] if os.path.isdir(folder) else []
    if zip_only:
        items = [p for p in items if p.lower().endswith(".zip")]
    if not items:
        raise UserError("Nothing found in '%s'.\nPut %s there first." % (os.path.basename(folder), what))
    if len(items) > 1 and zip_only:
        items.sort(key=os.path.getmtime, reverse=True)
        print("More than one zip in %s, using the newest: %s" % (os.path.basename(folder), os.path.basename(items[0])))
        return items[0]
    return folder if len(items) > 1 else items[0]


def free_name(path):
    if not os.path.exists(path):
        return path
    stem, ext = os.path.splitext(path)
    n = 2
    while os.path.exists("%s (%d)%s" % (stem, n, ext)):
        n += 1
    return "%s (%d)%s" % (stem, n, ext)


def main(argv):
    try:   # mission names can be in any language; never crash a console that can't show them
        sys.stdout.reconfigure(errors="replace")
    except Exception:
        pass
    print("GTA VI  PS5 save -> Victory import zip\n")
    if len(argv) in (3, 4):
        ps5_path, export_path = argv[1], argv[2]
        out_path = argv[3] if len(argv) == 4 else free_name(os.path.join(os.getcwd(), "Victory-import-PS5.zip"))
    elif len(argv) == 1:
        ps5_path = pick_single(PS5_DIR, "your decrypted PS5 save (zip or folder)")
        export_path = pick_single(EXPORT_DIR, "a save export zip from Victory (F1 menu > EXPORT SAVE)", zip_only=True)
        os.makedirs(OUT_DIR, exist_ok=True)
        out_path = free_name(os.path.join(OUT_DIR, "Victory-import-PS5.zip"))
    else:
        print(__doc__)
        return 2

    run(ps5_path, export_path, out_path)
    print("Next: copy this zip into the Saves folder next to your game (where Victory puts its\n"
          "export zips). In the game press F1 > IMPORT SAVE, pick it, and restart the game.")
    return 0


def run(ps5_path, export_path, out_path, log=print):
    """The whole conversion. Used by the command line, convert.bat and the .exe.
    Returns (number of converted saves, list of skipped slot names)."""
    tool = load_tool(log)

    log("Reading Victory export: %s" % export_path)
    root, entries = read_victory_export(export_path)
    n = check_export_format(root, entries)
    log("  OK (%d slots checked)\n" % n)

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
            title = hdr["title"]
            log("  %s  %s  %-32s  OK  (from %s)" % (name, when, title, label))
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

    write_import_zip(out_path, root, entries, slots)
    log("\n%d save(s) converted%s." % (len(slots), ", %d skipped: %s" % (len(skipped), ", ".join(skipped))
                                          if skipped else ""))
    log("\nDone! Your import file is:\n  %s\n" % out_path)
    return len(slots), skipped


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except UserError as e:
        print("\nERROR: %s" % e)
        sys.exit(1)
