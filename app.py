"""PS5-save-to-Victory.exe: the window for ps5_to_victory.py (Qt).

When it opens it asks for:
  1. your decrypted PS5 save zip (from Garlic Save Manager)
  2. where to save the import zip (your game's Saves folder, next to game_scarlett_master.exe)
then converts and writes "PS5 save for Victory import.zip" there.
You can also drop a zip on the window (or on the .exe).
"""
import os
import sys
import traceback

import ps5_to_victory as core
import victory_to_ps5 as rev
import ui_qt as ui

APP_NAME = "GTA VI - PS5 save to Victory"


class PS5ToVictory(ui.BaseWindow):
    go_text = "Convert to Victory"

    def __init__(self):
        super().__init__(APP_NAME, "Play your PS5 save in Victory",
                         "Turns your decrypted PS5 GTA VI save into a zip for Victory's F1 › IMPORT SAVE.",
                         "PS5 ➜ VICTORY", "settings.json")
        self.ps5_path = ""
        self.dest = self.settings.get("dest", "")
        self.step1 = self.add_step(1, "Your decrypted PS5 save",
                                   "The zip from Garlic Save Manager, e.g. PPSA38500_saves_dec.zip. No need to unzip it. "
                                   "You can also drop it on this window.", self.pick_ps5)
        self.step2 = self.add_step(2, "Save it in",
                                   "Your game's Saves folder, next to game_scarlett_master.exe "
                                   "(choosing the game folder works too).", self.pick_dest)
        if self.dest:
            self.step2.set_path(self.dest)
        self.finish_layout(self.go_text)

    # Always ask both questions when the app opens; the folder window starts where you saved last time.
    def first_run(self):
        if (self.ps5_path or self.pick_ps5()) and self.pick_dest():
            self.start()

    def use_ps5(self, path):
        if rev.zip_kind(path) == "victory":
            ui.warn(self, APP_NAME, "That zip is a Victory save (made by F1 › EXPORT SAVE), not your PS5 save.\n\n"
                                    "Choose the zip you got from Garlic Save Manager\n"
                                    "(for example PPSA38500_saves_dec.zip, usually in your Downloads).")
            return False
        self.ps5_path = path
        self.step1.set_path(path)
        self.settings["ps5_dir"] = os.path.dirname(path)
        self.save()
        return True

    def pick_ps5(self):
        while True:
            p = ui.ask_open_zip(self, "Step 1 of 2: choose your DECRYPTED PS5 save zip (from Garlic Save Manager)",
                                self.settings.get("ps5_dir") or ui.downloads())
            if not p:
                return False
            if self.use_ps5(p):
                return True

    def pick_dest(self):
        p = ui.ask_folder(self, "Step 2 of 2: where to save? Choose your game's Saves folder "
                                "(next to game_scarlett_master.exe)",
                          self.dest or ("C:\\Games" if os.path.isdir("C:\\Games") else ""))
        if not p:
            return False
        if os.path.isfile(os.path.join(p, "game_scarlett_master.exe")):
            p = os.path.join(p, "Saves")                  # the game folder was chosen: use its Saves folder
        self.dest = p
        self.step2.set_path(p)
        self.settings["dest"] = p
        self.save()
        return True

    def on_drop(self, path):
        self.use_ps5(path)

    def ready(self):
        if not self.ps5_path:
            return "First choose your decrypted PS5 save zip (step 1)."
        if not self.dest:
            return "Now choose where to save it: your game's Saves folder (step 2)."
        return None

    def job(self, log):
        return core.run(self.ps5_path, self.dest, log=log)

    def success(self, result):
        out, n, skipped = result
        extra = ("<br><b>Skipped</b> (damaged, no good copy): %s" % ", ".join(skipped)) if skipped else ""
        self.show_success("✓  %d save%s converted" % (n, "" if n == 1 else "s"), out,
                          "<b>Next:</b> in the game press <b>F1 › IMPORT SAVE</b>, pick this zip, and <b>restart the "
                          "game</b>. Victory puts the import in place at the next start, after saving your old save "
                          "as \"backup before import\"." + extra)


# ----------------------------------------------------------------------------------------------
def headless(ps5, dest):
    """PS5-save-to-Victory.exe <ps5 zip> <folder or output zip>: convert without a window.
    The log is written to ps5-to-victory.log next to the output (a windowed .exe has no console)."""
    lines = []
    try:
        out, _, _ = core.run(ps5, dest, log=lines.append)
        log_dir, code = os.path.dirname(out), 0
    except core.UserError as e:
        lines.append("ERROR: %s" % e)
        log_dir, code = (os.path.dirname(dest) if dest.lower().endswith(".zip") else dest), 1
    except Exception:
        lines.append(traceback.format_exc())
        log_dir, code = (os.path.dirname(dest) if dest.lower().endswith(".zip") else dest), 2
    try:
        os.makedirs(log_dir or ".", exist_ok=True)
        with open(os.path.join(log_dir or ".", "ps5-to-victory.log"), "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
    except OSError:
        pass
    return code


def main(argv):
    if len(argv) == 3:
        sys.exit(headless(argv[1], argv[2]))
    app = ui.make_app()
    w = PS5ToVictory()
    if len(argv) == 2 and os.path.isfile(argv[1]):     # a PS5 zip was dropped onto the .exe
        w.use_ps5(os.path.normpath(argv[1]))
    w.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    main(sys.argv)
