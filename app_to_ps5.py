"""Victory-save-to-PS5.exe: the window for victory_to_ps5.py (Qt).

  1. Victory saves: this PC's are found by themselves (or choose a zip from F1 > EXPORT SAVE)
  2. your decrypted PS5 save zip (from Garlic Save Manager), used as the template
  3. where to save (a normal "Save as" window)
Then encrypt the result back with your PS5 save tool and put it on your PS5.
NOT TESTED YET on a real PS5: the window says so.
"""
import os
import sys
import traceback

import ps5_to_victory as core
import victory_to_ps5 as rev
import ui_qt as ui

APP_NAME = "GTA VI - Victory save to PS5"


class VictoryToPS5(ui.BaseWindow):
    go_text = "Convert to PS5"

    def __init__(self):
        super().__init__(APP_NAME, "Take your Victory save back to PS5",
                         "Puts your Victory GTA VI story saves into your own PS5 save, ready to encrypt again.",
                         "VICTORY ➜ PS5", "settings-to-ps5.json")
        self.add_banner("⚠  NOT TESTED YET ON A REAL PS5",
                        "Nobody has loaded a save made by this app on a PS5 yet. Keep a backup of your original "
                        "PS5 save before you try it.")
        self.source = None                                 # None = this PC's Victory saves
        self.ps5_path = ""
        self.out = ""
        self.step1 = self.add_step(1, "Your Victory saves",
                                   "Found on this PC by themselves. To use a zip made by F1 › EXPORT SAVE instead, "
                                   "use the Choose button.", self.pick_source)
        self.step2 = self.add_step(2, "Your decrypted PS5 save",
                                   "The zip from Garlic Save Manager, made from YOUR PS5 (e.g. PPSA38500_saves_dec.zip). "
                                   "It holds your PS5 account's files. Your PS5 needs a save in each slot you bring back.",
                                   self.pick_ps5)
        self.step3 = self.add_step(3, "Save as", "Where to save the new PS5 save zip.", self.pick_dest)
        found = core.victory_save_folder()
        if found:   # show Victory's own saves folder (…\victory\data\7952987A\saves), wherever Victory keeps it
            self.step1.set_path(os.path.normpath(os.path.dirname(os.path.dirname(found))))
        self.finish_layout(self.go_text)

    def first_run(self):
        if not self.step1.field.text() and not self.pick_source():
            return
        if (self.ps5_path or self.pick_ps5()) and self.pick_dest():
            self.start()

    def use_source(self, path):
        if rev.zip_kind(path) == "ps5":
            ui.warn(self, APP_NAME, "That zip is your PS5 save, not a Victory save.\n\n"
                                    "For step 1, choose a zip made by F1 › EXPORT SAVE in the game\n"
                                    "(they are in the Saves folder next to your game).")
            return False
        self.source = path
        self.step1.set_path(path)
        self.settings["source_dir"] = os.path.dirname(path)
        self.save()
        return True

    def use_ps5(self, path):
        if rev.zip_kind(path) == "victory":
            ui.warn(self, APP_NAME, "That zip is a Victory save (made by F1 › EXPORT SAVE), not your PS5 save.\n\n"
                                    "For step 2, choose the zip you got from Garlic Save Manager\n"
                                    "(for example PPSA38500_saves_dec.zip, usually in your Downloads).")
            return False
        self.ps5_path = path
        self.step2.set_path(path)
        self.settings["ps5_dir"] = os.path.dirname(path)
        self.save()
        return True

    def pick_source(self):
        while True:
            p = ui.ask_open_zip(self, "Step 1 of 3: choose a Victory save zip (made by the in-game F1 menu › EXPORT SAVE)",
                                self.settings.get("source_dir") or ("C:\\Games" if os.path.isdir("C:\\Games") else ""))
            if not p:
                return False
            if self.use_source(p):
                return True

    def pick_ps5(self):
        while True:
            p = ui.ask_open_zip(self, "Step 2 of 3: choose your DECRYPTED PS5 save zip (from Garlic Save Manager)",
                                self.settings.get("ps5_dir") or ui.downloads())
            if not p:
                return False
            if self.use_ps5(p):
                return True

    def pick_dest(self):
        start_dir = os.path.dirname(self.out) if self.out else (self.settings.get("dest_dir") or ui.downloads())
        p = ui.ask_save_zip(self, "Step 3 of 3: save the new PS5 save as...", os.path.join(start_dir, rev.OUT_NAME))
        if not p:
            return False
        self.out = p
        self.step3.set_path(p)
        self.settings["dest_dir"] = os.path.dirname(p)
        self.save()
        return True

    def on_drop(self, path):
        kind = rev.zip_kind(path)
        if kind == "victory":
            self.use_source(path)
        elif kind == "ps5":
            self.use_ps5(path)
        else:
            ui.warn(self, APP_NAME, "That doesn't look like a Victory save or a decrypted PS5 save.")

    def ready(self):
        if not self.step1.field.text():
            return "No Victory saves on this PC: choose a zip made by F1 › EXPORT SAVE (step 1)."
        if not self.ps5_path:
            return "Choose your decrypted PS5 save zip (step 2)."
        if not self.out:
            return "Choose where to save the new zip (step 3)."
        return None

    def job(self, log):
        return rev.run(self.ps5_path, self.source or "-", self.out, log=log)

    def success(self, result):
        out, n, skipped = result
        extra = ("<br><b>Skipped</b> (see details): %s" % ", ".join(skipped)) if skipped else ""
        self.show_success("✓  %d save%s converted" % (n, "" if n == 1 else "s"), out,
                          "<b>Next:</b> keep a copy of your original PS5 save, then encrypt this zip with "
                          "<b>Garlic Save Manager</b> (the same way you decrypted it) and put it on your PS5.<br>"
                          "<span style='color:#FFCF70'>⚠ Not tested on a real PS5 yet.</span>" + extra)


# ----------------------------------------------------------------------------------------------
def headless(ps5, source, dest):
    """Victory-save-to-PS5.exe <PS5 save zip> <victory zip/folder or -> <folder or output zip>."""
    lines = []
    try:
        out, _, _ = rev.run(ps5, source, dest, log=lines.append)
        log_dir, code = os.path.dirname(out), 0
    except core.UserError as e:
        lines.append("ERROR: %s" % e)
        log_dir, code = (os.path.dirname(dest) if dest.lower().endswith(".zip") else dest), 1
    except Exception:
        lines.append(traceback.format_exc())
        log_dir, code = (os.path.dirname(dest) if dest.lower().endswith(".zip") else dest), 2
    try:
        os.makedirs(log_dir or ".", exist_ok=True)
        with open(os.path.join(log_dir or ".", "victory-to-ps5.log"), "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
    except OSError:
        pass
    return code


def main(argv):
    if len(argv) == 4:
        sys.exit(headless(argv[1], argv[2], argv[3]))
    app = ui.make_app()
    w = VictoryToPS5()
    if len(argv) == 2 and os.path.isfile(argv[1]):     # a zip was dropped onto the .exe
        w.on_drop(os.path.normpath(argv[1]))
    w.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    main(sys.argv)
