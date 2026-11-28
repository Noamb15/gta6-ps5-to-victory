![GTA VI save converter: PS5 ⇄ Victory](docs/images/banner.png)

# GTA VI: PS5 save ⇄ Victory

Play your **PS5 GTA VI story progress** on PC in **Victory** (the Xbox Series build), **and take it back to your PS5** afterwards.

| Direction | App |
|---|---|
| **PS5 ➜ Victory** | [⬇ PS5-save-to-Victory.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/PS5-save-to-Victory.exe), see [below](#ps5--victory-the-app) |
| **Victory ➜ PS5** | [⬇ Victory-save-to-PS5.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/Victory-save-to-PS5.exe), see [Victory ➜ PS5](#victory--ps5-take-your-save-back) |

You give it **only your decrypted PS5 save**. It makes the whole `.zip` for Victory's **IMPORT SAVE** (in-game **F1** menu).
Made for [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) and other VIctory builds with save import/export.

> Tested and working: real PS5 story saves were converted and loaded in Victory with game build 1.0.2.1.
> Also tested with: only the autosave, a single save, 13 saves, only PS5 backup copies, damaged saves, the Garlic zip as-is,
> and mission names in other languages. Every zip is checked against Victory's own import rules.
> Anything it doesn't recognize is reported clearly, and it never writes a broken save.

---

## What you need

1. **Victory** with GTA VI working.
2. **Your PS5 save, decrypted** with a PS5 save tool such as **Garlic Save Manager**.
   The zip it gives you (like `PPSA38500_saves_dec.zip`) is exactly what you need. No need to unzip it.
3. Internet access the first time you run it (see [Credits](#credits)).

## PS5 ➜ Victory: the app

**[⬇ Download PS5-save-to-Victory.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/PS5-save-to-Victory.exe)** (from the [Releases](https://github.com/Noamb15/gta6-ps5-to-victory/releases) page)

**1. Open the app.** It asks you 2 things, one after the other:
   - **Your decrypted PS5 save zip** (from Garlic Save Manager)
   - **Where to save:** choose your game's **`Saves`** folder (next to `game_scarlett_master.exe`).
     Choosing the game folder itself works too. Next time, this window opens in the same folder, so it's one click.

![The app when it opens](docs/images/1-app-opened.png)

**2. It converts on its own.**
   If you closed one of the windows, press **Choose...**, then **Convert to Victory**.

![PS5 save and Saves folder chosen](docs/images/2-files-chosen.png)

**3. Done!** It lists every save it converted, including your autosave.
   **`PS5 save for Victory import.zip`** is now in your `Saves` folder. **Open folder** shows it to you.

![Conversion done](docs/images/3-done.png)

**4. In the game, press F1 ➜ IMPORT SAVE** and pick `PS5 save for Victory import.zip`.
   **Restart the game:** Victory puts the import in place at the next start (it first zips your old save as "backup before import").
   Then pick your save from **Load Game**. 🎉

> **Tip:** you can also drag your PS5 zip onto `PS5-save-to-Victory.exe`.

> **"Windows protected your PC"?** The app isn't code-signed (that costs money), so Windows warns about every new `.exe`.
> Click **More info** ➜ **Run anyway**. All the code is in this repo, and you can build the `.exe` files yourself (see [Build it yourself](#build-it-yourself)).

### Command line (optional)

`gta6save.exe` (on the [Releases](https://github.com/Noamb15/gta6-ps5-to-victory/releases) page) does both directions in a console window.
**Double-click it** and it asks you step by step (drag your files into the window), then waits for Enter so you can read the result.
Or give it everything at once:

```
gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip]
gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save]
```

## What's in the import zip

| What | From |
|---|---|
| **All** your story saves, with the same slot numbers, including the **autosave** | your **PS5 save** |
| Your Victory profile (`Player`), so it isn't reset | **this PC's Victory saves**, found on its own. If there are none, the game makes a new profile. |

**Your game settings stay as they are:** Victory never imports game settings, and the zip has no `storage` folder.

**Already played on Victory?** That's fine, it's the normal case (start the game at least once before converting).
Your Victory story saves are **replaced** by your PS5 ones, because Victory's import swaps the whole saves folder.
They aren't lost: Victory first zips them into `Saves` as **"backup before import …"**, and you can import that zip again any time.
Your Victory **profile** is kept, even if the game is saving at that moment (it waits and uses the last complete copy).

### Any number of saves works

It doesn't matter if you have 1 save, 10 saves, or only the autosave. The tool finds every story save on its own:

| Where it is on PS5 | What it is |
|---|---|
| `sdimg_SAVEDATASARC0000/SARC0000`, `…SARC0001`, … | your manual save slots |
| `sdimg_sce_sdmemory/memory.dat` | the **autosave** (it becomes `SARC0015`, like on Xbox) |
| `sdimg_sce_bu_…` | backup copies the PS5 keeps, used only if a main copy is damaged |

If a save is damaged and has no backup, that one save is skipped (it tells you which), and all the others are still converted.

## Victory ➜ PS5: take your save back

> [!WARNING]
> # ⚠️ NOT TESTED YET ON A REAL PS5
> Nobody has loaded a save made by this app on a PS5 yet. **Keep a backup of your original PS5 save** before trying it.
> If you try it, please tell us in an issue whether it worked.

Played on PC and want to continue on your PS5? **[⬇ Victory-save-to-PS5.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/Victory-save-to-PS5.exe)**

**What you need:** your **decrypted PS5 save zip** (from Garlic Save Manager, made from your own PS5).
It's used as the template: a PS5 save holds files only your PS5 account can make, so the result works on **your** PS5.
Get a fresh one from your PS5 if you can.

**1. Open the app.** Step 1 already shows your Victory saves folder, found by itself.
   To use a zip made by F1 ➜ EXPORT SAVE instead, press **Choose...** there.
   Then it asks for your **decrypted PS5 save zip** (from Garlic, e.g. `PPSA38500_saves_dec.zip`), and where to save the new zip in a normal **Save as** window.
   If you pick the wrong zip (a Victory save instead of your PS5 save, or the other way round), it tells you and asks again.

![The Victory to PS5 app when it opens](docs/images/to-ps5-1-app-opened.png)

**2. Done!** You get **`Victory save for PS5 (decrypted).zip`**, laid out exactly like your PS5 save zip.

![Victory to PS5 done](docs/images/to-ps5-3-done.png)

**3. Keep a copy of your original PS5 save.** Then encrypt the new zip with **Garlic Save Manager** (the same way you decrypted it) and put it on your PS5.

What it changes in your PS5 save, and nothing else:

| What | How |
|---|---|
| Each story save (`SARC0000`, …) and the autosave (`memory.dat`) | replaced with your Victory save, in the main copy and the PS5's backup copy |
| The save's title in the PS5 menu (`SUBTITLE` in `param.sfo`) | set to the mission name |
| Everything else (profile, settings, account files, `chives.json`, icons) | untouched, byte for byte |

- **A PS5 slot with no Victory save** (for example your PS5 has `SARC0003` but Victory doesn't) stays as it was on your PS5.
- **A Victory save with no PS5 slot yet** is skipped, and the app tells you which one. Make a save in that slot on your PS5 (or let it autosave), decrypt it again, and run the app again.

> **Tested:** your Victory saves, Victory's own Xbox-made saves, other languages, an unzipped PS5 folder, missing slots, and no PS5 autosave.
> A full circle (PS5 ➜ Victory ➜ PS5) gives back **every file of the PS5 save byte for byte**, with both PS5 saves tested.
> The last step, encrypting with Garlic and loading on a PS5, can't be tested from a PC. Keep your original PS5 save.

Command line: `gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip, or - for this PC] [where to save]`

## Troubleshooting

| Message | What to do |
|---|---|
| `No PS5 GTA VI story saves (SARC files) were found` | The save is still locked by the PS5. Decrypt it with a PS5 save tool first. |
| `already fully decrypted (JSAV/JSON)` | You gave it the output of another save tool. Use the zip straight from your PS5 save tool. |
| `already an Xbox/Victory save` | That's a Victory save, not a PS5 one. Choose your PS5 save. |
| `uses save format version N` / `unusual save flags` | Your save comes from a game update this tool doesn't know yet. Please open an issue. |
| `may come from a game region or update this tool does not support yet` | Every save failed its checks. Please open an issue with the messages. |
| `Victory's saves use a layout this tool does not know` | Victory or the game changed its save format. The tool stops so nothing breaks. Please open an issue. |
| The game says **"Couldn't load"** | Your PS5 game is probably on a newer update than your Victory game dump. Update the dump to the same version. |

## How it works

GTA VI encrypts its story saves (`SARC` files) the same way on PS5 and Xbox, with the **same key**.
So the encrypted save data is copied over **unchanged**. Only the small Xbox-specific parts are rebuilt:

1. **Header:** format version `1` (PS5) ➜ `2` (Xbox), plus its checksum (Jenkins one-at-a-time, seed `0x4BF672ED`).
2. **Integrity trailer:** the 32-byte SHA-256-based code at the end of the file.
3. **Slot files:** the `1` (save header) and `manifest` files that Victory/Xbox keeps next to every save, in a folder named `SARCnnnn~<FNV-1a 64 hash>`.

Safety checks on every run:
- It rebuilds the `1` and `manifest` files of every save Victory has on this PC and compares them byte for byte. If anything differs, it stops.
- Every converted save is decrypted again, and must give back **exactly** the same game data as your PS5 save, with all integrity checks passing.
- Your input files are never changed. A new zip is always written, never overwriting an old one.

Everything is written in **Rust**:

| File | What it is |
|---|---|
| [`src/asav.rs`](src/asav.rs) | the save container: header, checksum, integrity trailer, decryption and all the checks |
| [`src/ps5_to_victory.rs`](src/ps5_to_victory.rs) | PS5 ➜ Victory |
| [`src/victory_to_ps5.rs`](src/victory_to_ps5.rs) | Victory ➜ PS5 (the same steps in reverse, version `2` ➜ `1`) |
| [`src/victory.rs`](src/victory.rs) | Victory's save layout, slot files, and reading this PC's Victory profile |
| [`src/params.rs`](src/params.rs) | downloads and checks alfizari's file, and reads the key values from it |
| [`src/files.rs`](src/files.rs) | reading zips (also zips inside zips) and folders, writing zips |
| [`src/gui/ui.rs`](src/gui/ui.rs) | the shared app window ([egui](https://github.com/emilk/egui)) |
| [`src/bin/`](src/bin) | the two apps and the `gta6save` command-line tool |

The Rust version was checked against the earlier Python version (v1.5.0) on 32 test cases: every zip it makes is identical, file for file and byte for byte.

### Build it yourself

Install [Rust](https://rustup.rs), then run:

```
cargo build --release
```

The apps appear in `target\release`: `PS5-save-to-Victory.exe`, `Victory-save-to-PS5.exe` and `gta6save.exe`.

## Credits

This was only possible thanks to:

- **[alfizari](https://github.com/alfizari)**: [GTA-6-Save-decrypt](https://github.com/alfizari/GTA-6-Save-decrypt), which figured out the GTA VI save encryption (AES key, integrity trailer, header checksum).
  This tool uses their `gta6_save_tool.py` for the crypto. It is **not copied into this repo**: it is downloaded on first run from [one fixed commit](https://github.com/alfizari/GTA-6-Save-decrypt/blob/ea3b8f4b83cd50c49c253016258994c5e912d7a9/gta6_save_tool.py) and checked against a SHA-256 hash, so a changed file is never run.
- **[earthonion](https://github.com/earthonion)**: checksum fixes, credited in GTA-6-Save-decrypt.
- **[LilBigJP](https://github.com/LilBigJP)**: [ztrx-ps5-save-import](https://github.com/LilBigJP/ztrx-ps5-save-import), the first PS5-to-Xbox importer. It documented the Xbox slot layout (`1` save header and `manifest`).
- **[trustno1-coder](https://github.com/trustno1-coder)**: [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), the VIctory build this was made and tested with,
  including the **F1 ➜ EXPORT SAVE / IMPORT SAVE** save sharing that this tool's zips are made for.
- **[Marvisak](https://github.com/Marvisak)**: [VIctory](https://github.com/Marvisak/VIctory), the Xbox Series compatibility layer itself, and
  **[readmet3xt-lab](https://github.com/readmet3xt-lab)**: [foxhound](https://github.com/readmet3xt-lab/foxhound), plus everyone else credited in their READMEs.
- **Garlic Save Manager**: for decrypting PS5 saves.
- **[egui / eframe](https://github.com/emilk/egui)** (app windows), **[rfd](https://github.com/PolyMeilex/rfd)** (file dialogs) and the Rust crates `zip`, `sha2`, `aes`, `ctr`, `serde_json`, `ureq`, `flate2` and `chrono`, all MIT / Apache-2.0.
- Built by [Noamb15](https://github.com/Noamb15) with help from Claude (Anthropic).

## Disclaimer

Unofficial fan tool. Not affiliated with or endorsed by Rockstar Games, Take-Two, Sony, Microsoft, or the VIctory / VIctory-NVIDIA developers.
This repo contains **no game files, no saves, and no keys**. Only use it with saves you own. Keep backups.

## License

The code in this repo is [MIT licensed](LICENSE). `gta6_save_tool.py` belongs to its author (alfizari) and is not part of this repo.
The apps show **"Made by Noamb15"** at the bottom; clicking it opens [@BusiNoam on X](https://x.com/BusiNoam).
