"""Window app for ps5_to_victory.py (this is what the .exe runs).

When it opens it asks for:
  1. your decrypted PS5 save zip (from Garlic Save Manager)
  2. where to save the import zip (your game's Saves folder, next to game_scarlett_master.exe)
then converts and writes "PS5 save for Victory import.zip" there.
"""
import json
import os
import queue
import subprocess
import sys
import threading
import traceback
import tkinter as tk
from tkinter import filedialog, messagebox, ttk

import ps5_to_victory as core

APP_NAME = "GTA VI - PS5 save to Victory"
SETTINGS = os.path.join(os.environ.get("LOCALAPPDATA") or core.HERE, "gta6-ps5-to-victory", "settings.json")


def load_settings():
    try:
        with open(SETTINGS, "r", encoding="utf-8") as f:
            return json.load(f)
    except Exception:
        return {}


def save_settings(s):
    try:
        os.makedirs(os.path.dirname(SETTINGS), exist_ok=True)
        with open(SETTINGS, "w", encoding="utf-8") as f:
            json.dump(s, f)
    except Exception:
        pass


class App:
    def __init__(self, root):
        self.root = root
        self.settings = load_settings()
        self.ps5 = tk.StringVar()
        self.dest = tk.StringVar(value=self.settings.get("dest", ""))
        self.status = tk.StringVar(value="Choose your PS5 save to start.")
        self.q = queue.Queue()
        self.out_path = None
        self.busy = False

        root.title(APP_NAME)
        root.minsize(720, 480)
        try:
            ttk.Style().theme_use("vista")
        except Exception:
            pass

        f = ttk.Frame(root, padding=14)
        f.pack(fill="both", expand=True)
        f.columnconfigure(1, weight=1)

        ttk.Label(f, text="Play your PS5 GTA VI save in Victory", font=("Segoe UI", 13, "bold")).grid(
            row=0, column=0, columnspan=3, sticky="w", pady=(0, 10))

        ttk.Label(f, text="1. Decrypted PS5 save:").grid(row=1, column=0, sticky="w")
        ttk.Entry(f, textvariable=self.ps5, state="readonly").grid(row=1, column=1, sticky="ew", padx=6, pady=4)
        ttk.Button(f, text="Choose...", command=self.pick_ps5).grid(row=1, column=2)

        ttk.Label(f, text="2. Save it in:").grid(row=2, column=0, sticky="w")
        ttk.Entry(f, textvariable=self.dest, state="readonly").grid(row=2, column=1, sticky="ew", padx=6, pady=4)
        ttk.Button(f, text="Choose...", command=self.pick_dest).grid(row=2, column=2)

        bar = ttk.Frame(f)
        bar.grid(row=3, column=0, columnspan=3, sticky="ew", pady=10)
        self.go = ttk.Button(bar, text="3. Convert", command=self.start)
        self.go.pack(side="left")
        self.open_btn = ttk.Button(bar, text="Open folder", command=self.open_folder, state="disabled")
        self.open_btn.pack(side="left", padx=8)
        ttk.Label(bar, textvariable=self.status).pack(side="left", padx=8)

        box = ttk.LabelFrame(f, text="What's happening", padding=4)
        box.grid(row=4, column=0, columnspan=3, sticky="nsew")
        f.rowconfigure(4, weight=1)
        self.log_box = tk.Text(box, height=16, wrap="word", font=("Consolas", 9), state="disabled")
        sb = ttk.Scrollbar(box, command=self.log_box.yview)
        self.log_box.configure(yscrollcommand=sb.set)
        self.log_box.pack(side="left", fill="both", expand=True)
        sb.pack(side="right", fill="y")

        self.log("Step 1: choose the zip you got from Garlic Save Manager (no need to unzip it).")
        self.log("Step 2: choose where to save: your game's Saves folder (next to game_scarlett_master.exe).")
        self.log("Then in the game press F1 > IMPORT SAVE, pick the new zip, and restart the game.\n")
        root.after(100, self.pump)
        root.after(300, lambda: self.first_run())   # looked up late, so main() can replace it

    # -- helpers --------------------------------------------------------------------------------
    def log(self, text):
        self.log_box.configure(state="normal")
        self.log_box.insert("end", text + "\n")
        self.log_box.see("end")
        self.log_box.configure(state="disabled")

    def pump(self):
        try:
            while True:
                kind, value = self.q.get_nowait()
                if kind == "log":
                    self.log(value)
                elif kind == "done":
                    self.finish(*value)
        except queue.Empty:
            pass
        self.root.after(100, self.pump)

    def first_run(self):
        # Always ask both questions; the folder window opens where you saved last time.
        if self.pick_ps5() and self.pick_dest():
            self.start()

    def pick_ps5(self):
        p = filedialog.askopenfilename(
            parent=self.root, title="Choose your DECRYPTED PS5 save zip (from Garlic Save Manager)",
            initialdir=self.settings.get("ps5_dir") or os.path.expanduser("~\\Downloads"),
            filetypes=[("Zip files", "*.zip"), ("All files", "*.*")])
        if p:
            self.ps5.set(os.path.normpath(p))
            self.settings["ps5_dir"] = os.path.dirname(p)
            save_settings(self.settings)
        return bool(p)

    def pick_dest(self):
        p = filedialog.askdirectory(
            parent=self.root, mustexist=True,
            title="Where to save? Choose your game's Saves folder (next to game_scarlett_master.exe)",
            initialdir=self.dest.get() or ("C:\\Games" if os.path.isdir("C:\\Games") else None))
        if p:
            p = os.path.normpath(p)
            if os.path.isfile(os.path.join(p, "game_scarlett_master.exe")):
                p = os.path.join(p, "Saves")              # the game folder was chosen: use its Saves folder
            self.dest.set(p)
            self.settings["dest"] = p
            save_settings(self.settings)
        return bool(p)

    # -- conversion -----------------------------------------------------------------------------
    def start(self):
        if self.busy:
            return
        if not self.ps5.get():
            messagebox.showinfo(APP_NAME, "First choose your decrypted PS5 save zip (step 1).", parent=self.root)
            return
        if not self.dest.get():
            messagebox.showinfo(APP_NAME, "Now choose where to save it: your game's Saves folder (step 2).",
                                parent=self.root)
            return
        self.busy = True
        self.go.state(["disabled"])
        self.open_btn.state(["disabled"])
        self.status.set("Converting, please wait...")
        threading.Thread(target=self.work, args=(self.ps5.get(), self.dest.get()), daemon=True).start()

    def work(self, ps5, dest):
        put = lambda m: self.q.put(("log", m))
        try:
            out, n, skipped = core.run(ps5, dest, log=put)
            self.q.put(("done", (True, (out, n, skipped))))
        except core.UserError as e:
            self.q.put(("done", (False, str(e))))
        except Exception as e:
            put(traceback.format_exc())
            self.q.put(("done", (False, "Something went wrong: %s" % e)))

    def finish(self, ok, info):
        self.busy = False
        self.go.state(["!disabled"])
        if not ok:
            self.status.set("Failed - see the message.")
            self.log("\nERROR: " + info)
            messagebox.showerror(APP_NAME, info, parent=self.root)
            return
        self.out_path, n, skipped = info
        self.open_btn.state(["!disabled"])
        self.status.set("Done! %d save(s) converted." % n)
        msg = ("Done! %d save(s) converted.\n\nYour import file:\n%s\n\n"
               "Next:\n1. In the game press F1 > IMPORT SAVE and pick this zip.\n"
               "   (It must be in the Saves folder next to your game.)\n"
               "2. Restart the game: Victory puts the import in place at the next start,\n"
               "   after saving your old save as \"backup before import\"." % (n, self.out_path))
        if skipped:
            msg += "\n\nSkipped (damaged, no good copy): " + ", ".join(skipped)
        messagebox.showinfo(APP_NAME, msg, parent=self.root)

    def open_folder(self):
        if self.out_path and os.path.exists(self.out_path):
            subprocess.Popen(["explorer", "/select,", self.out_path])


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
    root = tk.Tk()
    app = App(root)
    if len(argv) == 2 and os.path.isfile(argv[1]):     # a PS5 zip was dropped onto the .exe
        app.ps5.set(os.path.normpath(argv[1]))
        app.first_run = lambda: app.pick_dest() and app.start()
    root.mainloop()


if __name__ == "__main__":
    main(sys.argv)
