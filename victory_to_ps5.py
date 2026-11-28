#!/usr/bin/env python3
"""
GTA VI: Victory (Xbox) save  ->  PS5 save

The opposite of ps5_to_victory.py. Give it:
  1. your Victory saves: found on this PC by itself, or a zip from the in-game F1 menu > EXPORT SAVE
  2. your own decrypted PS5 save (the zip from Garlic Save Manager). It is used as the template:
     a PS5 save holds files only your PS5 account can make (param.sfo, keystone, ...).
It writes a zip in exactly the same layout as your PS5 save zip, with your Victory story saves
in it. Encrypt it back with your PS5 save tool (Garlic Save Manager) and put it on your PS5.

Command line:
  python victory_to_ps5.py <decrypted PS5 save zip> [victory export zip/folder | -] [where to save]
  ("-" or nothing = this PC's Victory saves)

What changes, per story save:
  - ASAV header version 2 (Xbox) -> 1 (PS5), plus the header checksum and the integrity trailer
    (the encrypted save data itself is copied unchanged: same key on both platforms)
  - the save's file in its PS5 slot folder (SARCnnnn, or memory.dat for the autosave), in the
    main copy and in the PS5's backup copy (sdimg_sce_bu_*)
  - the save title the PS5 shows (SUBTITLE in sce_sys/param.sfo)
Everything else in your PS5 save stays byte for byte as it was (profile, settings, account files).
"""
import io
import os
import struct
import sys
import time
import zipfile

import ps5_to_victory as core
from ps5_to_victory import UserError

HDR = 0x170
OUT_NAME = "Victory save for PS5 (decrypted).zip"
AUTOSAVE = "SARC0015"                       # the autosave slot; on PS5 it lives in sce_sdmemory/memory.dat


# ----------------------------------------------------------------------------------------------
# Xbox -> PS5 for one save
# ----------------------------------------------------------------------------------------------
def convert_to_ps5(tool, raw):
    """Xbox ASAV v2 story save -> PS5 ASAV v1 story save. Raises if any check fails."""
    hdr = tool.parse_header(raw)
    if hdr["version"] != 2 or hdr["flags"] != 0x180 or not hdr["checksum_ok"]:
        raise UserError("%s: not a Victory story save this tool understands" % hdr.get("slot"))
    end = hdr["stored"]
    jsav_xbox, _, rep = tool.decrypt_save(raw, log=lambda m: None)
    if not rep["ok"]:
        raise UserError("%s: the Victory save failed its own integrity checks (damaged?)" % hdr["slot"])
    h = bytearray(raw[:HDR])
    struct.pack_into("<I", h, 0x04, 1)                            # ASAV v1 = PS5
    struct.pack_into("<I", h, 0x160, tool.header_checksum(bytes(h)))
    body = bytes(h) + raw[HDR:end - 32]                           # encrypted data, unchanged
    f = body + tool.save_tag(body)                                # new integrity trailer
    jsav_ps5, _, rep2 = tool.decrypt_save(f, log=lambda m: None)
    if not (rep2["ok"] and rep2["tag_ok"] and rep2["header"]["version"] == 1 and jsav_ps5 == jsav_xbox):
        raise RuntimeError("%s: converted save failed verification" % hdr["slot"])
    return f, hdr


# ----------------------------------------------------------------------------------------------
# Reading the Victory saves
# ----------------------------------------------------------------------------------------------
def read_victory_saves(source, log=print):
    """{slot name: (description, Xbox save bytes)} from this PC's Victory saves (source None/'-'),
    or from a Victory export zip / save folder."""
    found = {}
    if source in (None, "", "-"):
        folder = core.victory_save_folder()
        if not folder:
            raise UserError("No Victory saves found on this PC.\n"
                            "Start the game in Victory and save, or choose a zip from F1 > EXPORT SAVE.")
        log("Reading this PC's Victory saves: %s" % folder)
        for slot in sorted(os.listdir(folder)):
            if not slot.startswith("SARC") or "~" not in slot:
                continue
            got = core.read_container(folder, slot)
            if got is None:
                log("  note: %s could not be read cleanly (is the game saving right now?), skipped" % slot.split("~")[0])
                continue
            found[slot.split("~")[0]] = ("%s/%s" % (slot.split("~")[0], got[0]), got[1]["0"])
    else:
        log("Reading Victory saves: %s" % source)
        best = {}
        for name, data in core.iter_files(source):
            parts = name.replace("\\", "/").split("!")[-1].split("/")
            if len(parts) < 3 or parts[-1] != "0" or not parts[-2][:1] == "v" or not parts[-2][1:].isdigit():
                continue
            slot = parts[-3]
            if not slot.startswith("SARC") or "~" not in slot or data[:4] != b"ASAV":
                continue
            n, ver = slot.split("~")[0], int(parts[-2][1:])
            if n not in best or ver > best[n][0]:
                best[n] = (ver, "%s/v%d" % (n, ver), data)
        found = {n: (d, data) for n, (_, d, data) in best.items()}
    if not found:
        if source not in (None, "", "-") and any("sdimg_" in n for n, _ in core.iter_files(source)):
            raise UserError("The zip you chose as your Victory saves is a PS5 save, not a Victory save.\n"
                            "Use your Victory saves folder (step 1 fills it in by itself),\n"
                            "or choose a zip made by F1 > EXPORT SAVE.")
        raise UserError("No Victory story saves (SARC) were found there.\n"
                        "Save in the game first, or choose a zip made by F1 > EXPORT SAVE.")
    return dict(sorted(found.items()))


# ----------------------------------------------------------------------------------------------
# The PS5 template (your own decrypted PS5 save)
# ----------------------------------------------------------------------------------------------
def read_template(path):
    """All entries of the decrypted PS5 save, in order: [(name, ZipInfo or None, bytes)].
    Accepts the Garlic zip (also a zip inside a zip) or an unzipped folder."""
    if os.path.isdir(path):
        # Same layout as the Garlic zip ("PPSA38500/sdimg_.../..."): when the chosen folder holds
        # the sdimg_* folders itself, its name is the first part of every path.
        top = path.rstrip("\\/")
        holds_sdimg = any(d.startswith("sdimg_") for d in os.listdir(top))
        base = os.path.dirname(top) if holds_sdimg else top
        entries = []
        for root, dirs, files in os.walk(top):
            dirs.sort()
            for fn in sorted(files):
                p = os.path.join(root, fn)
                rel = os.path.relpath(p, base).replace("\\", "/")
                entries.append((rel, None, open(p, "rb").read()))
        return entries
    if not zipfile.is_zipfile(path):
        raise UserError("Not a zip file: %s\nChoose the zip from your PS5 save tool (Garlic Save Manager)." % path)
    with zipfile.ZipFile(path) as z:
        infos = z.infolist()
        inner = [i for i in infos if i.filename.lower().endswith(".zip")]
        if not any("sdimg_" in i.filename for i in infos) and len(inner) == 1:      # zip inside a zip
            data = z.read(inner[0])
            with zipfile.ZipFile(io.BytesIO(data)) as z2:
                return [(i.filename, i, b"" if i.is_dir() else z2.read(i)) for i in z2.infolist()]
        return [(i.filename, i, b"" if i.is_dir() else z.read(i)) for i in infos]


def zip_kind(path):
    """A quick look at a chosen zip/folder: 'ps5' (decrypted PS5 save), 'victory' (Victory save) or None."""
    try:
        names = [n.replace("\\", "/") for n, _ in core.iter_files(path)] if os.path.isdir(path) else \
                [i.filename for i in zipfile.ZipFile(path).infolist()]
    except Exception:
        return None
    if any("sdimg_" in n for n in names):
        return "ps5"
    if any(n.startswith("saves/") or "/saves/" in n for n in names):
        return "victory"
    return None


def ps5_slot_files(entries, tool):
    """Where each story save lives in the PS5 save: {slot name: [entry index, ...]} (main + backup)."""
    where = {}
    for idx, (name, info, data) in enumerate(entries):
        if data[:4] != b"ASAV" or len(data) < HDR:
            continue
        try:
            hdr = tool.parse_header(data)
        except Exception:
            continue
        if hdr["slot"].startswith("SARC") and hdr["version"] == 1:
            where.setdefault(hdr["slot"], []).append(idx)
    return where


def set_sfo_string(sfo, key, value):
    """Change one text field of a PS5 param.sfo in place (within its maximum length)."""
    magic, ver, key_table, data_table, count = struct.unpack_from("<4sIIII", sfo, 0)
    if magic != b"\0PSF":
        raise ValueError("not a param.sfo")
    out = bytearray(sfo)
    for i in range(count):
        at = 20 + 16 * i
        key_off, fmt, length, max_len, data_off = struct.unpack_from("<HHIII", sfo, at)
        name = sfo[key_table + key_off:sfo.index(b"\0", key_table + key_off)].decode("ascii")
        if name != key:
            continue
        if fmt != 0x0204:
            raise ValueError("%s is not a text field" % key)
        raw = value.encode("utf-8")
        while len(raw) + 1 > max_len:                           # cut at a character boundary
            value = value[:-1]
            raw = value.encode("utf-8")
        raw += b"\0"
        start = data_table + data_off
        out[start:start + max_len] = raw.ljust(max_len, b"\0")
        struct.pack_into("<I", out, at + 4, len(raw))
        return bytes(out)
    raise ValueError("%s not found in param.sfo" % key)


def sfo_string(sfo, key):
    magic, ver, key_table, data_table, count = struct.unpack_from("<4sIIII", sfo, 0)
    for i in range(count):
        key_off, fmt, length, max_len, data_off = struct.unpack_from("<HHIII", sfo, 20 + 16 * i)
        if sfo[key_table + key_off:sfo.index(b"\0", key_table + key_off)].decode("ascii") == key:
            return sfo[data_table + data_off:data_table + data_off + length].rstrip(b"\0").decode("utf-8", "replace")
    return None


# ----------------------------------------------------------------------------------------------
# The whole conversion
# ----------------------------------------------------------------------------------------------
def output_path(target):
    if target.lower().endswith(".zip"):
        return target
    os.makedirs(target, exist_ok=True)
    return core.free_name(os.path.join(target, OUT_NAME))


def run(ps5_template, victory_source, target, log=print):
    """Returns (zip path, saves converted, list of skipped slot names)."""
    tool = core.load_tool(log)
    xbox = read_victory_saves(victory_source, log)
    log("  found %d story save(s)\n" % len(xbox))

    log("Reading your decrypted PS5 save (template): %s" % ps5_template)
    entries = read_template(ps5_template)
    where = ps5_slot_files(entries, tool)
    if not where:
        if any(n.replace("\\", "/").startswith("saves/") or (d[:4] == b"ASAV" and d[4:8] == b"\2\0\0\0")
               for n, _, d in entries):
            raise UserError("The zip you chose as your PS5 save is a Victory save (made by F1 > EXPORT SAVE),\n"
                            "not your PS5 save.\n\n"
                            "For your PS5 save, choose the zip from Garlic Save Manager\n"
                            "(for example PPSA38500_saves_dec.zip, usually in your Downloads).")
        raise UserError("No PS5 GTA VI story saves were found in your PS5 save.\n"
                        "Choose the zip from your PS5 save tool AFTER decrypting it (Garlic Save Manager).")
    log("  it has these story save slots: %s\n" % ", ".join(sorted(where)))

    new = {}                                   # entry index -> new bytes
    done, skipped = 0, []
    log("Converting:")
    for slot, (desc, raw) in xbox.items():
        if slot not in where:
            if slot == AUTOSAVE:
                log("  %s  SKIPPED: your PS5 save has no autosave yet. Let the game autosave once on your PS5,\n"
                    "            decrypt it again, and run this again." % slot)
            else:
                log("  %s  SKIPPED: your PS5 save has no %s save yet. Make a save in that slot on your PS5,\n"
                    "            decrypt it again, and run this again." % (slot, slot))
            skipped.append(slot)
            continue
        try:
            f, hdr = convert_to_ps5(tool, raw)
        except Exception as e:
            log("  %s  SKIPPED: %s" % (slot, e))
            skipped.append(slot)
            continue
        ok = True
        for idx in where[slot]:
            name, info, old = entries[idx]
            if len(old) >= len(f) and name.endswith("memory.dat"):
                data = f + old[len(f):]      # memory.dat keeps its fixed size; the rest is left as the PS5 left it
            elif name.endswith("memory.dat"):
                ok = False                                       # would not fit the PS5 autosave file
                break
            else:
                data = f
            new[idx] = data
            sfo_name = name.rsplit("/", 1)[0] + "/sce_sys/param.sfo"
            for j, (n2, _, d2) in enumerate(entries):
                if n2 == sfo_name:
                    try:
                        new[j] = set_sfo_string(d2, "SUBTITLE", hdr["title"])
                    except ValueError:
                        pass                                     # title is only cosmetic
        if not ok:
            for idx in where[slot]:
                new.pop(idx, None)
            log("  %s  SKIPPED: too big for the PS5 autosave file" % slot)
            skipped.append(slot)
            continue
        when = time.strftime("%Y-%m-%d %H:%M", time.localtime(hdr["timestamp"]))
        log("  %s  %s  %-32s  OK  (from Victory %s)" % (slot, when, hdr["title"], desc))
        done += 1
    if not done:
        raise UserError("None of your Victory saves could be put into your PS5 save, so no zip was made.")

    untouched = sorted(set(where) - set(xbox))
    if untouched:
        log("\nKept as they were on your PS5 (no Victory save for them): %s" % ", ".join(untouched))

    out = output_path(target)
    part = out + ".part"
    written = set()   # some PS5 save zips hold every file twice (identical copies): write each name once
    with zipfile.ZipFile(part, "w", zipfile.ZIP_DEFLATED) as z:
        for idx, (name, info, data) in enumerate(entries):
            if name in written:
                continue
            written.add(name)
            data = new.get(idx, data)
            if info is None:
                z.writestr(zipfile.ZipInfo(name, time.localtime()[:6]), data, zipfile.ZIP_DEFLATED)
            elif info.is_dir():
                z.writestr(info, b"")
            else:
                z.writestr(info, data, info.compress_type)
    os.replace(part, out)
    log("\n%d save(s) converted%s." % (done, ", %d skipped: %s" % (len(skipped), ", ".join(skipped)) if skipped else ""))
    log("\nDone! Your PS5 save (still decrypted) is:\n  %s\n" % out)
    return out, done, skipped


NEXT_STEPS = ("Next: encrypt this zip back with your PS5 save tool (Garlic Save Manager), the same way you\n"
              "decrypted it, and put it on your PS5. Keep a copy of your original PS5 save, just in case.")


def main(argv):
    try:
        sys.stdout.reconfigure(errors="replace")
    except Exception:
        pass
    print("GTA VI  Victory save -> PS5 save\n")
    if len(argv) < 2 or len(argv) > 4:
        print(__doc__)
        return 2
    template = argv[1]
    source = argv[2] if len(argv) >= 3 else "-"
    target = argv[3] if len(argv) == 4 else os.getcwd()
    run(template, source, target)
    print(NEXT_STEPS)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except UserError as e:
        print("\nERROR: %s" % e)
        sys.exit(1)
