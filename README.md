![GTA VI save converter: PS5 ⇄ Victory, Mandy, VODKA, LarpCity](docs/images/banner-larpcity.png)

# GTA 6 save converter: PS5 ⇄ PC (Victory, Mandy, VODKA, LarpCity)

Play your **PS5 GTA VI story progress** on PC in **Victory**, **Mandy**, **VODKA** or **LarpCity** (all run the Xbox Series build), **and take it back to your PS5** afterwards.
In other words: a **GTA 6 save transfer from PS5 to PC and from PC back to PS5**, for your story saves and your autosave.
Works with a **jailbroken PS5** (Garlic Save Manager) and, through [garlicsaves.com](https://garlicsaves.com/), with a **normal PS5** too.

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/L4L01R5S8A)

| Direction | App |
|---|---|
| **PS5 ➜ Victory** | [⬇ PS5-save-to-Victory.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/PS5-save-to-Victory.exe), see [below](#ps5--victory-the-app) |
| **Victory ➜ PS5** | [⬇ Victory-save-to-PS5.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/Victory-save-to-PS5.exe), see [Victory ➜ PS5](#victory--ps5-take-your-save-back) |
| **PS5 ⇄ Mandy** | the same two apps: pick **Mandy** at the top, see [Mandy (Leonida launcher)](#mandy-leonida-launcher) |
| **PS5 ⇄ VODKA** | the same two apps: pick **VODKA** at the top, see [VODKA](#vodka) |
| **PS5 ⇄ LarpCity** | the same two apps: pick **LarpCity** at the top, see [LarpCity](#larpcity) |
| **Victory ⇄ Mandy** | a separate app that works both ways: [Victory to Mandy](https://github.com/Noamb15/gta6-victory-to-mandy) |

You give it **only your decrypted PS5 save**. It makes the whole `.zip` for Victory's **IMPORT SAVE** (in-game **F1** menu).
Made for [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) and other VIctory builds with save import/export,
for [Mandy](https://github.com/ProjectLeonida/mandy) (the Leonida launcher's **Saves › Restore**),
and for [VODKA](https://github.com/skuza-oss/vodka) and [LarpCity](https://github.com/larpcity/larp) (straight into their save folder, with a backup first).

> Tested and working: real PS5 story saves were converted and loaded in Victory with game build 1.0.2.1.
> Also tested with: only the autosave, a single save, 13 saves, only PS5 backup copies, damaged saves, the Garlic zip as-is,
> and mission names in other languages. Every zip is checked against Victory's own import rules.
> Anything it doesn't recognize is reported clearly, and it never writes a broken save.

---

## What you need

1. **Victory**, **Mandy**, **VODKA** or **LarpCity** with GTA VI working.
2. **Your PS5 save, decrypted** with **Garlic Save Manager**: the `PPSA38500_saves_dec.zip` it gives you.
   No need to unzip it. See [Get your decrypted PS5 save](#get-your-decrypted-ps5-save) for how to get it and how it should look.
3. Internet access the first time you run it (see [Credits](#credits)).

## Get your decrypted PS5 save

Both apps need your PS5 save **decrypted**, as Garlic Save Manager exports it. Here's how to get the right zip:

> **No jailbroken PS5?** Decrypt your save on [garlicsaves.com](https://garlicsaves.com/decrypt) instead (see
> [Normal PS5: garlicsaves.com](#normal-ps5-no-jailbreak-garlicsavescom)). Its zips work too, including the ones that keep
> the original save inside a `chives.dat` next to a decrypted copy.

1. Open **Garlic Save Manager** for your PS5 and go to the **BROWSE** tab.
2. Find **Grand Theft Auto VI** (`PPSA38500`) and click the **⋮** next to its name.
3. Choose **Export All Decrypted**, then **Download**.
   You get **`PPSA38500_saves_dec.zip`** (a second one is named `PPSA38500_saves_dec (1).zip` and so on, which works the same).

> [!IMPORTANT]
> Choose **Export All *Decrypted***, not **Export All Saves**. *Export All Saves* gives `PPSA38500_saves.zip`, which is still **encrypted**,
> and the apps can't read it (they tell you so).

**This is how the right zip looks inside.** Don't unzip it or change it: the apps take it as it is.

```
PPSA38500_saves_dec.zip
└── PPSA38500/
    ├── sdimg_SAVEDATASARC0000/            ← a story save: one folder per slot (SARC0000, SARC0001, …)
    │   ├── SARC0000                         the save itself (a few hundred KB)
    │   ├── chives.json
    │   └── sce_sys/                         param.sfo, keystone, icon0.png
    ├── sdimg_SAVEDATASARC0001/ …
    ├── sdimg_sce_sdmemory/
    │   └── memory.dat                     ← the autosave (2 MB)
    ├── sdimg_SAVEDATAPlayer/              ← your PS5 profile
    ├── sdimg_SAVEDATASettingsProfileSettings/
    ├── sdimg_SAVEDATA00/                  ← an empty save the game makes (no save data in it)
    └── sdimg_sce_bu_…/                    ← the PS5's backup copies of the saves above
```

How many `sdimg_SAVEDATASARC…` folders you have depends on how many save slots you used. One is enough, and so is just the autosave.

| | ✅ Right: decrypted | ❌ Wrong: still encrypted |
|---|---|---|
| Name | `PPSA38500_saves_dec.zip` | `PPSA38500_saves.zip` |
| Each `sdimg_…` inside `PPSA38500` | a **folder** with files in it (`SARC0000`, `chives.json`, `sce_sys`) | a **single file** of 6 to 20 MB, no folders |
| Where it came from | ⋮ ➜ **Export All Decrypted** | ⋮ ➜ Export All Saves |

**Going Victory ➜ PS5?** Export a **fresh** decrypted zip from your PS5 right before you convert. The app uses it as the template,
and needs a save in every slot you bring back (see [below](#victory--ps5-take-your-save-back)).

## PS5 ➜ Victory: the app

**[⬇ Download PS5-save-to-Victory.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/PS5-save-to-Victory.exe)** (from the [Releases](https://github.com/Noamb15/gta6-ps5-to-victory/releases) page)

**1. Open the app.** At the top, **Play it on** is **Victory** (for Mandy, pick **Mandy** and see [Mandy (Leonida launcher)](#mandy-leonida-launcher)).
   It asks you 2 things, one after the other:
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
gta6save ps5-to-victory <decrypted PS5 save zip/folder/file> [where to save: folder or .zip] [--mandy | --vodka | --larpcity]
gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip/folder, or - for this PC] [where to save] [--mandy | --vodka | --larpcity]
```

`--mandy` makes the zip for Mandy, or reads this PC's Mandy saves. `--vodka` puts the saves straight into VODKA
(backing up VODKA's saves first), or reads this PC's VODKA saves. `--larpcity` does the same for LarpCity.
Double-clicking `gta6save.exe` lets you pick all eight directions.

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

> [!TIP]
> # ✅ TESTED ON A REAL PS5
> Saves made by this app were imported with Garlic Save Manager, then loaded and played on a real PS5
> (story slots and the autosave), with the right names and progress in the game's load menu.
> Still **keep a backup of your original PS5 save** before you import, just in case.

Played on PC and want to continue on your PS5? **[⬇ Victory-save-to-PS5.exe](https://github.com/Noamb15/gta6-ps5-to-victory/releases/latest/download/Victory-save-to-PS5.exe)**

**What you need:** a **fresh decrypted PS5 save zip** from your own PS5: Garlic ➜ BROWSE ➜ ⋮ next to GTA VI ➜ **Export All Decrypted**
(see [Get your decrypted PS5 save](#get-your-decrypted-ps5-save)).
It's used as the template: a PS5 save holds files only your PS5 account can make, so the result works on **your** PS5.

**1. Open the app.** At the top, pick **your PS5** and **how you want the files**:

| Your PS5 | Files you get | How to put them on your PS5 |
|---|---|---|
| **Jailbroken PS5 (Garlic Save Manager)** ✅ tested | **All in one zip** (default) | Garlic Save Manager's **IMPORT**: steps below |
| **Normal PS5 (garlicsaves.com)** | **One zip per save** (default), because garlicsaves.com encrypts one save at a time | garlicsaves.com's **Encrypt**: see [Normal PS5: garlicsaves.com](#normal-ps5-no-jailbreak-garlicsavescom) |

   You can switch between **All in one zip** and **One zip per save** for either PS5. The app remembers your choices.

   Step 1 already shows your Victory saves folder, found by itself.
   To use a zip made by F1 ➜ EXPORT SAVE instead, press **Choose...** there.
   Then it asks for your **decrypted PS5 save zip** (from Garlic, e.g. `PPSA38500_saves_dec.zip`), and where to save the new zip in a normal **Save as** window.
   If you pick the wrong zip (a Victory save instead of your PS5 save, or the other way round), it tells you and asks again.

![The Victory to PS5 app when it opens](docs/images/to-ps5-1-app-opened.png)

**2. Done!** You get **`Victory save for PS5 (Garlic import).zip`**. It holds **only what Garlic needs**: one folder per save
to import, inside a `PPSA38500` folder, plus **`HOW TO IMPORT INTO GARLIC.txt`**, which says which save each folder is.

![Victory to PS5 done](docs/images/to-ps5-3-done.png)

**3. Import it with Garlic Save Manager.** Keep a copy of your original PS5 save first (the zip Garlic gave you when you decrypted it).
   1. **Unzip** `Victory save for PS5 (Garlic import).zip` and **open the `PPSA38500` folder** inside it.
   2. **Select all the folders in it**: click one, then press **Ctrl+A**.
   3. In Garlic, open the **IMPORT** tab and **drag the selected folders onto it, all together**.
      Garlic imports each folder as its own save (*"Import complete … (updated)"*) and replaces that slot on your PS5.
   4. Start the game and load your save. The load menu shows each save's mission and progress, e.g. *"Building a Life (17%)"*.

   | In the `PPSA38500` folder | What it is |
   |---|---|
   | `sdimg_SAVEDATASARC0000`, `…0001`, … | your story saves, one folder per slot |
   | `sdimg_sce_sdmemory` | your autosave |

   **Don't drag the `PPSA38500` folder itself:** Garlic would say *"Folder must contain one sce_sys/param.sfo"*, because that folder holds several saves.
   **Not in the zip, on purpose.** They stay as they are on your PS5, and you don't need to import them:

   | Folder | Why it's left out |
   |---|---|
   | `sdimg_SAVEDATAPlayer` | your PS5 profile, not story progress. Victory's profile is laid out differently (the PS5 one has extra PS5-only fields), so your PS5 keeps its own, just like Victory keeps its own in the other direction. |
   | `sdimg_SAVEDATASettingsProfileSettings` | your PS5 game settings. Victory has no such save (it keeps its settings in `settings.xml`). |
   | `sdimg_SAVEDATA00` | an empty save the game makes: just a name, with no save data in it |
   | `sdimg_sce_bu_…` | the PS5's backup copies, which point at the same slots as the folders above |
   | any slot Victory has no save for | your PS5 save in that slot stays as it is |

What's in each save folder, compared with your PS5 save:

| What | How |
|---|---|
| The story save (`SARC0000`, …) or the autosave (`memory.dat`) | your Victory save |
| What the PS5 load menu shows (`SUBTITLE` and `SAVEDATA_LIST_PARAM` in `param.sfo`) | set from your Victory save, so the menu shows its mission and progress, e.g. "Building a Life (17%)" |
| Everything else in the folder (account files, `chives.json`, icon) | the same as in your PS5 save, byte for byte |

- **A PS5 slot with no Victory save** (for example your PS5 has `SARC0003` but Victory doesn't) isn't in the zip, so it stays as it is on your PS5.
- **A Victory save with no PS5 slot yet** is skipped, and the app tells you which one. Make a save in that slot on your PS5 (or let it autosave), decrypt it again, and run the app again.

> **Tested:** your Victory saves, Victory's own Xbox-made saves, other languages, an unzipped PS5 folder, missing slots, and no PS5 autosave.
> A full circle (PS5 ➜ Victory ➜ export ➜ PS5) gives back **every save byte for byte**, tested with a real Victory export.
> **And on a real PS5:** a full circle (PS5 save ➜ Victory ➜ F1 EXPORT SAVE ➜ this app ➜ Garlic's IMPORT ➜ PS5) loaded and played,
> with every story save and the autosave showing the right mission and progress in the game's load menu.

Command line: `gta6save victory-to-ps5 <decrypted PS5 save zip> [victory export zip, or - for this PC] [where to save] [--normal-ps5] [--per-save | --all-in-one]`

### Normal PS5 (no jailbreak): garlicsaves.com

> [!IMPORTANT]
> **Keep a backup of your original PS5 save** before you put a converted save on your PS5.

[garlicsaves.com](https://garlicsaves.com/) (by earthonion, who also made Garlic Save Manager) decrypts and encrypts PS5 saves online,
for **your PS5 account ID**, so you don't need a jailbroken PS5.

**1. Get your decrypted PS5 save:** on [garlicsaves.com › Decrypt](https://garlicsaves.com/decrypt), upload your encrypted save and download the decrypted zip.
   That zip is your template (step 2 of the app).

![garlicsaves.com Decrypt page](docs/images/garlicsaves-decrypt.png)

**2. Make the files:** open **Victory-save-to-PS5.exe**, pick **Normal PS5 (garlicsaves.com)** at the top (it picks **One zip per save** for you),
   choose your decrypted zip, and press **Convert to PS5**. You get a folder **`Victory save for PS5 (garlicsaves.com)`** with:
   - one zip per save, like `SARC0000 - Slam Dunk.zip` and `Autosave - Coffee Break.zip` (each holds exactly one save folder with `sce_sys`, as garlicsaves.com wants)
   - **`HOW TO PUT IT ON YOUR PS5 (garlicsaves.com).txt`**, which says which save each zip is

![Victory to PS5 for a normal PS5](docs/images/to-ps5-normal-done.png)

**3. Encrypt them:** on [garlicsaves.com › Encrypt](https://garlicsaves.com/encrypt), pick **your profile (account ID)**: it must be the PS5 account the save goes to.
   Then upload **one** zip (**browse zip**) and press **Encrypt**. Do it once for each zip.

![garlicsaves.com Encrypt page](docs/images/garlicsaves-encrypt.png)

**4. Put them on your PS5** the way garlicsaves.com shows, start the game and load your save.

## Mandy (Leonida launcher)

[Mandy](https://github.com/ProjectLeonida/mandy) keeps GTA VI's saves **exactly like Victory** (same folders, same files), so both apps work with it.
Just pick **Mandy** at the top of the app.

To move saves between **Victory and Mandy** (no PS5), use [**Victory to Mandy**](https://github.com/Noamb15/gta6-victory-to-mandy): it works both ways, Victory ➜ Mandy and Mandy ➜ Victory.

> **Tested:** PS5 saves converted with these apps were restored in Mandy and loaded in the game, with the right names and progress.
> A Mandy save converted to PS5 and back gives back **every file byte for byte**.

### PS5 ➜ Mandy

1. Open **PS5-save-to-Victory.exe** and pick **Mandy (Leonida launcher › Saves › Restore)** under **Play it on**.
2. Choose your decrypted PS5 save zip and **any folder** to save in (for example Downloads). You get **`PS5 save for Mandy restore.zip`**.
3. **Close the game.** In the **Leonida launcher**, open **Saves**, press **Restore …**, and pick that zip.
4. Start the game and load your save.

![PS5 to Mandy done](docs/images/ps5-to-mandy-done.png)

- **Mandy backs up your current saves first** (a `…-before-restore.zip` in its backups folder), so you can go back.
- It only replaces the saves in the zip: **your Mandy profile and settings stay**, and so does any slot the PS5 save doesn't have.
- The zip keeps **Mandy's own profile** (Player), the same way the Victory zip keeps Victory's.

### Mandy ➜ PS5

1. Open **Victory-save-to-PS5.exe** and pick **Mandy (Leonida launcher)** under **Your saves are in**.
   Step 1 then shows Mandy's saves folder (`%LOCALAPPDATA%\Leonida\d3d12\data\7952987A\saves`), found by itself.
   You can also **Choose…** a backup zip from the launcher's **Saves › Back up**.
2. The rest is the same as [Victory ➜ PS5](#victory--ps5-take-your-save-back): your PS5 template, your PS5 type, and where to save.

![Mandy to PS5](docs/images/mandy-to-ps5.png)

## VODKA

[VODKA](https://github.com/skuza-oss/vodka) keeps GTA VI's saves **exactly like Victory and Mandy** (same folders, same files),
in `%APPDATA%\app.skuza.vodka\data` (or `%LOCALAPPDATA%\larp\data`, or `LARP_DATA_DIR` if you set it).
VODKA has no save import, so the app puts your saves **straight into VODKA's save folder**, carefully:

- **It backs up VODKA's current saves first**, to `%APPDATA%\app.skuza.vodka\save-backups\VODKA saves before PS5 import <date>.zip`.
- **It won't run while VODKA is open.** Close VODKA (and the game) first.
- It adds each save **the way VODKA itself saves**: as a new version, one higher than what's there, so VODKA loads it.
- **Your VODKA profile and settings stay as they are.** Slots the PS5 save doesn't have stay too.

### PS5 ➜ VODKA

1. **Close VODKA.** Open **PS5-save-to-Victory.exe** and pick **VODKA (straight in)** under **Play it on**.
2. Choose your decrypted PS5 save zip. **Save it in** already shows VODKA's data folder, found by itself.
3. Press **Convert**. Then start VODKA and load your save.

![PS5 to VODKA done](docs/images/ps5-to-vodka-done.png)

**To undo:** close VODKA, empty `…\data\7952987A\saves`, and unzip the backup into it.

### VODKA ➜ PS5

1. Open **Victory-save-to-PS5.exe** and pick **VODKA** under **Your saves are in**. Step 1 shows VODKA's saves folder, found by itself.
2. The rest is the same as [Victory ➜ PS5](#victory--ps5-take-your-save-back).

> **Tested:** PS5 saves put into VODKA with this app **loaded in the game**. A VODKA save converted to PS5 and back gives back every
> file **byte for byte**, and the installed saves pass VODKA's own loading rule (profile and settings untouched).

## LarpCity

[LarpCity](https://github.com/larpcity/larp) keeps GTA VI's saves **exactly like the others** (VODKA is built on LarpCity's save code).
LarpCity has no save import either, so it works **like VODKA: straight into its save folder**, with the same care:

- **It backs up LarpCity's current saves first**, to `Larp\save-backups\LarpCity saves before PS5 import <date>.zip`.
- **It won't run while LarpCity (`larp.exe`) is open.** Close the game first.
- It adds each save **the way LarpCity itself saves**: a new, higher version, with the `blobs` file LarpCity writes next to it.
- **Your profile and settings stay as they are.**

**Where are LarpCity's saves?** In the **`data`** folder inside your **`Larp`** folder (next to `series-s.cmd` / `series-x.cmd`),
because those launchers set `LARP_DATA_DIR` there. Started some other way, it's `%LOCALAPPDATA%\larp\data`.
The app looks in `LARP_DATA_DIR`, `%LOCALAPPDATA%\larp\data` and a `Larp` folder in the usual places
(Desktop, Downloads, Documents, `C:\Games`, `D:\Games`, `C:\`, `D:\`). If it doesn't find yours, press **Choose…** and pick your `Larp` folder.

### PS5 ➜ LarpCity

1. **Close the game.** Open **PS5-save-to-Victory.exe** and pick **LarpCity (straight in)** under **Play it on**.
2. Choose your decrypted PS5 save zip. **Save it in** shows LarpCity's `data` folder (or press **Choose…** and pick your `Larp` folder).
3. Press **Convert**. Then start the game with `series-s.cmd` / `series-x.cmd` and load your save.

![PS5 to LarpCity done](docs/images/ps5-to-larpcity-done.png)

**To undo:** close the game, empty `…\data\7952987A\saves`, and unzip the backup into it.

### LarpCity ➜ PS5

1. Open **Victory-save-to-PS5.exe** and pick **LarpCity** under **Your saves are in**. If step 1 is empty, press **Choose…** and pick
   `Larp\data\7952987A\saves`.
2. The rest is the same as [Victory ➜ PS5](#victory--ps5-take-your-save-back).

> **Tested:** checked against LarpCity's own save code (`xgamesave.rs`) on a copy of a real save folder: the converted saves are the
> newest complete versions LarpCity loads, the `blobs` count is right, and profile and settings are untouched. LarpCity ➜ PS5 gives
> the same PS5 files byte for byte as the same saves from VODKA. Not loaded in the game yet: if you try it, please tell me in an issue.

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
- **[ProjectLeonida](https://github.com/ProjectLeonida)**: [Mandy](https://github.com/ProjectLeonida/mandy), whose save notes and launcher (Saves › Back up / Restore) the Mandy support follows.
- **[skuza-oss](https://github.com/skuza-oss)**: [VODKA](https://github.com/skuza-oss/vodka), whose save code (`xgamesave.rs`) the VODKA support follows.
- **[LarpCity](https://github.com/larpcity)**: [larp](https://github.com/larpcity/larp), whose save code (`xgamesave.rs`) and save notes the LarpCity support follows.
- **[egui / eframe](https://github.com/emilk/egui)** (app windows), **[rfd](https://github.com/PolyMeilex/rfd)** (file dialogs) and the Rust crates `zip`, `sha2`, `aes`, `ctr`, `serde_json`, `ureq`, `flate2` and `chrono`, all MIT / Apache-2.0.
- Built by [Noamb15](https://github.com/Noamb15) with help from Claude (Anthropic).

## Disclaimer

Unofficial fan tool. Not affiliated with or endorsed by Rockstar Games, Take-Two, Sony, Microsoft, or the VIctory / VIctory-NVIDIA developers.
This repo contains **no game files, no saves, and no keys**. Only use it with saves you own. Keep backups.

## License

The code in this repo is [MIT licensed](LICENSE). `gta6_save_tool.py` belongs to its author (alfizari) and is not part of this repo.
The apps show **"Made by Noamb15"** at the bottom; clicking it opens [@BusiNoam on X](https://x.com/BusiNoam).
Next to it are links to this repo and to [Ko-fi](https://ko-fi.com/noamb15). If this tool helped you, you can support it there:

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/L4L01R5S8A)
