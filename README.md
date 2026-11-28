# GTA VI: PS5 save ➜ Victory

Play your **PS5 GTA VI story progress** on PC in **Victory** (the Xbox Series build).

You give it your decrypted PS5 save. It gives you a `.zip` that Victory's **IMPORT SAVE** (in-game **F1** menu) accepts.
Made for [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) and other VIctory builds with save import/export.

> Tested and working: real PS5 story saves were converted and loaded in Victory with game build 1.0.2.1.
> Also tested with: only the autosave, a single save, 13 saves, only PS5 backup copies, damaged saves, the Garlic zip as-is,
> and mission names in other languages. Anything it doesn't recognize is reported clearly, and it never writes a broken save.

---

## What you need

1. **Victory** with GTA VI working. You must have saved in-game at least once.
2. **Your PS5 save, decrypted** with a PS5 save tool such as **Garlic Save Manager**.
   The zip it gives you (like `PPSA38500_saves_dec.zip`) is exactly what you need. No need to unzip it.
3. Internet access the first time you run it (see [Credits](#credits)).

## Easiest way: the app (no Python needed)

**[⬇ Download PS5-save-to-Victory.exe](https://github.com/noamb14/gta6-ps5-to-victory/releases/latest/download/PS5-save-to-Victory.exe)** (from the [Releases](https://github.com/noamb14/gta6-ps5-to-victory/releases) page)

**Before you start:** in the game, press **F1** and choose **EXPORT SAVE**. That makes a `.zip` in the **`Saves`** folder next to your game.

**1. Open the app.** It asks you for 2 files, one after the other:
   - **Your decrypted PS5 save zip** (from Garlic Save Manager)
   - **The Victory export zip** you just made

![The app when it opens](docs/images/1-app-opened.png)

**2. Both files are filled in** and it starts converting on its own.
   If you closed one of the file windows, press **Choose...**, then **3. Convert**.

![Both files chosen](docs/images/2-files-chosen.png)

**3. Done!** It lists every save it converted, including your autosave.
   Your import file, **`PS5 save for Victory import.zip`**, is saved **next to the Victory export**, so it's already in your `Saves` folder.
   **Open folder** shows it to you.

![Conversion done](docs/images/3-done.png)

**4. In the game, press F1 ➜ IMPORT SAVE** and pick `PS5 save for Victory import.zip`.
   **Restart the game:** Victory puts the import in place at the next start (it first zips your old save as "backup before import").
   Then pick your save from **Load Game**. 🎉

> **Tip:** you can also drag your PS5 zip onto `PS5-save-to-Victory.exe`. Then it only asks for the Victory export.

> **"Windows protected your PC"?** The app isn't code-signed (that costs money), so Windows warns about every new `.exe`.
> Click **More info** ➜ **Run anyway**. All the code is in this repo, and you can build the `.exe` yourself with `build_exe.bat`.

## Other way: the script (needs Python)

You need **Python 3.8 or newer** from <https://www.python.org/downloads/>. During install, tick **"Add python.exe to PATH"**.

1. **Download this repo:** click the green **Code** button ➜ **Download ZIP**, then unzip it anywhere.
2. **In the game, press F1 ➜ EXPORT SAVE.** Put that `.zip` into the folder **`2-put-victory-export-here`**.
3. **Put your decrypted PS5 save** into **`1-put-ps5-save-here`**.
   The zip from **Garlic Save Manager** (like `PPSA38500_saves_dec.zip`) works **as-is**, no need to unzip it.
   An unzipped folder works too.
4. **Double-click `convert.bat`.** When it says **Done!**, your file is in **`3-your-import-file`**.
5. Copy `Victory-import-PS5.zip` into the **`Saves`** folder next to your game (where Victory puts its export zips).
   In the game press **F1 ➜ IMPORT SAVE**, pick it, and **restart the game**.

Then pick your save from **Load Game**. 🎉

### Command line (optional)

```
python ps5_to_victory.py <ps5 save zip/folder/file> <victory export.zip> [output.zip]
```

## What ends up in the import zip

| From | What |
|---|---|
| Your **PS5 save** | **All** your story saves, with the same slot numbers, including the **autosave** |
| Your **Victory export** | Your Victory profile (`Player`) and `storage` folder (Victory keeps your own game settings) |

Your Victory story saves (including the Xbox autosave) are **left out**, so the game can't load them by mistake.
Victory makes its own "backup before import" zip when you import, so your old saves are not lost.

### Any number of saves works

It doesn't matter if you have 1 save, 10 saves, or only the autosave. The tool finds every story save on its own:

| Where it is on PS5 | What it is |
|---|---|
| `sdimg_SAVEDATASARC0000/SARC0000`, `…SARC0001`, … | your manual save slots |
| `sdimg_sce_sdmemory/memory.dat` | the **autosave** (it becomes `SARC0015`, like on Xbox) |
| `sdimg_sce_bu_…` | backup copies the PS5 keeps, used only if a main copy is damaged |

If a save is damaged and has no backup, that one save is skipped (it tells you which), and all the others are still converted.

## Troubleshooting

| Message | What to do |
|---|---|
| `No PS5 GTA VI story saves (SARC files) were found` | The save is still locked by the PS5. Decrypt it with a PS5 save tool first. |
| `already fully decrypted (JSAV/JSON)` | You gave it the output of another save tool. Use the zip straight from your PS5 save tool. |
| `already an Xbox/Victory save` | That's a Victory save, not a PS5 one. Choose your PS5 save. |
| `uses save format version N` / `unusual save flags` | Your save comes from a game update this tool doesn't know yet. Please open an issue. |
| `may come from a game region or update this tool does not support yet` | Every save failed its checks. Please open an issue with the messages. |
| `does not look like a Victory save export` | Use the zip from Victory's **F1 ➜ EXPORT SAVE**, not some other zip. |
| `The Victory export uses a save layout this tool does not know` | Victory or the game changed its save format. The tool stops so nothing breaks. Please open an issue. |
| `Python is not installed` | Install Python (see above) and tick "Add python.exe to PATH". |
| The game says **"Couldn't load"** | Your PS5 game is probably on a newer update than your Victory game dump. Update the dump to the same version. |

## How it works

GTA VI encrypts its story saves (`SARC` files) the same way on PS5 and Xbox, with the **same key**.
So the encrypted save data is copied over **unchanged**. Only the small Xbox-specific parts are rebuilt:

1. **Header:** format version `1` (PS5) ➜ `2` (Xbox), plus its checksum (Jenkins one-at-a-time, seed `0x4BF672ED`).
2. **Integrity trailer:** the 32-byte SHA-256-based code at the end of the file.
3. **Slot files:** the `1` (save header) and `manifest` files that Victory/Xbox keeps next to every save, in a folder named `SARCnnnn~<FNV-1a 64 hash>`.

Safety checks on every run:
- It rebuilds the `1` and `manifest` files of every save in your Victory export and compares them byte for byte. If anything differs, it stops.
- Every converted save is decrypted again, and must give back **exactly** the same game data as your PS5 save, with all integrity checks passing.
- Your input files are never changed. A new zip is always written, never overwriting an old one.

All the conversion code is in [`ps5_to_victory.py`](ps5_to_victory.py) (under 400 lines with comments).
The app's window is [`app.py`](app.py). It runs the exact same conversion code.

### Build the .exe yourself

Install Python 3.8+, then double-click **`build_exe.bat`**. It installs [PyInstaller](https://pyinstaller.org) in a separate `.buildenv` folder and creates `dist\PS5-save-to-Victory.exe`.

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
- Built by [noamb14](https://github.com/noamb14) with help from Claude (Anthropic).

## Disclaimer

Unofficial fan tool. Not affiliated with or endorsed by Rockstar Games, Take-Two, Sony, Microsoft, or the VIctory / VIctory-NVIDIA developers.
This repo contains **no game files, no saves, and no keys**. Only use it with saves you own. Keep backups.

## License

The code in this repo is [MIT licensed](LICENSE). `gta6_save_tool.py` belongs to its author (alfizari) and is not part of this repo.
