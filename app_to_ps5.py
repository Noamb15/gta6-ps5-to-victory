"""Window app for victory_to_ps5.py (this is what Victory-save-to-PS5.exe runs).

  1. Victory saves: this PC's are found by themselves (or choose a zip from F1 > EXPORT SAVE)
  2. your decrypted PS5 save zip (from Garlic Save Manager), used as the template
  3. where to save
Then encrypt the result back with your PS5 save tool and put it on your PS5.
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
import victory_to_ps5 as rev

APP_NAME = "GTA VI - Victory save to PS5"
SETTINGS = os.path.join(os.environ.get("LOCALAPPDATA") or core.HERE, "gta6-ps5-to-victory", "settings-to-ps5.json")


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
        self.source = None                          # None = this PC's Victory saves
        self.source_text = tk.StringVar()
        self.ps5 = tk.StringVar()
        self.dest = tk.StringVar()                   # the new zip; asked every time ("Save as")
        self.status = tk.StringVar(value="Choose your files to start.")
        self.q = queue.Queue()
        self.out_path = None
        self.busy = False

        root.title(APP_NAME)
        root.minsize(720, 500)
        try:
            ttk.Style().theme_use("vista")
        except Exception:
            pass

        f = ttk.Frame(root, padding=14)
        f.pack(fill="both", expand=True)
        f.columnconfigure(1, weight=1)
        ttk.Label(f, text="Take your Victory GTA VI save back to PS5", font=("Segoe UI", 13, "bold")).grid(
            row=0, column=0, columnspan=3, sticky="w", pady=(0, 10))

        ttk.Label(f, text="1. Victory saves:").grid(row=1, column=0, sticky="w")
        ttk.Entry(f, textvariable=self.source_text, state="readonly").grid(row=1, column=1, sticky="ew", padx=6, pady=4)
        ttk.Button(f, text="Choose...", command=self.pick_source).grid(row=1, column=2)

        ttk.Label(f, text="2. Your decrypted PS5 save:").grid(row=2, column=0, sticky="w")
        ttk.Entry(f, textvariable=self.ps5, state="readonly").grid(row=2, column=1, sticky="ew", padx=6, pady=4)
        ttk.Button(f, text="Choose...", command=self.pick_ps5).grid(row=2, column=2)

        ttk.Label(f, text="3. Save as:").grid(row=3, column=0, sticky="w")
        ttk.Entry(f, textvariable=self.dest, state="readonly").grid(row=3, column=1, sticky="ew", padx=6, pady=4)
        ttk.Button(f, text="Choose...", command=self.pick_dest).grid(row=3, column=2)

        bar = ttk.Frame(f)
        bar.grid(row=4, column=0, columnspan=3, sticky="ew", pady=10)
        self.go = ttk.Button(bar, text="4. Convert", command=self.start)
        self.go.pack(side="left")
        self.open_btn = ttk.Button(bar, text="Open folder", command=self.open_folder, state="disabled")
        self.open_btn.pack(side="left", padx=8)
        ttk.Label(bar, textvariable=self.status).pack(side="left", padx=8)

        box = ttk.LabelFrame(f, text="What's happening", padding=4)
        box.grid(row=5, column=0, columnspan=3, sticky="nsew")
        f.rowconfigure(5, weight=1)
        self.log_box = tk.Text(box, height=16, wrap="word", font=("Consolas", 9), state="disabled")
        sb = ttk.Scrollbar(box, command=self.log_box.yview)
        self.log_box.configure(yscrollcommand=sb.set)
        self.log_box.pack(side="left", fill="both", expand=True)
        sb.pack(side="right", fill="y")

        self.log("Step 1: your Victory saves are found on this PC by themselves (or choose a zip from F1 > EXPORT SAVE).")
        self.log("Step 2: choose your decrypted PS5 save zip (from Garlic Save Manager). It holds your PS5 account's")
        self.log("        files, so the result works on YOUR PS5. Your PS5 needs a save in each slot you bring back.")
        self.log("Step 3: choose where to save the new zip (a normal \"Save as\" window).")
        self.log("Then encrypt the new zip with Garlic Save Manager and put it on your PS5.\n")
        found = core.victory_save_folder()
        if found:   # show Victory's own saves folder (…\victory\data\7952987A\saves), wherever Victory keeps it
            self.source_text.set(os.path.normpath(os.path.dirname(os.path.dirname(found))))
        root.after(100, self.pump)
        root.after(300, lambda: self.first_run())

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
        if not self.source_text.get() and not self.pick_source():
            return
        if self.pick_ps5() and self.pick_dest():
            self.start()

    def pick_source(self):
        while True:
            p = filedialog.askopenfilename(
                parent=self.root, title="Step 1 of 3: choose a Victory save zip (made by the in-game F1 menu > EXPORT SAVE)",
                initialdir=self.settings.get("source_dir") or ("C:\\Games" if os.path.isdir("C:\\Games") else None),
                filetypes=[("Zip files", "*.zip"), ("All files", "*.*")])
            if not p:
                return False
            if rev.zip_kind(p) == "ps5":
                messagebox.showwarning(APP_NAME, "That zip is your PS5 save, not a Victory save.\n\n"
                                       "For step 1, choose a zip made by F1 > EXPORT SAVE in the game\n"
                                       "(they are in the Saves folder next to your game).", parent=self.root)
                continue
            self.source = os.path.normpath(p)
            self.source_text.set(self.source)
            self.settings["source_dir"] = os.path.dirname(p)
            save_settings(self.settings)
            return True

    def pick_ps5(self):
        while True:
            p = filedialog.askopenfilename(
                parent=self.root,
                title="Step 2 of 3: choose your DECRYPTED PS5 save zip (from Garlic Save Manager, e.g. PPSA38500_saves_dec.zip)",
                initialdir=self.settings.get("ps5_dir") or os.path.expanduser("~\\Downloads"),
                filetypes=[("Zip files", "*.zip"), ("All files", "*.*")])
            if not p:
                return False
            if rev.zip_kind(p) == "victory":
                messagebox.showwarning(APP_NAME, "That zip is a Victory save (made by F1 > EXPORT SAVE), not your PS5 save.\n\n"
                                       "For step 2, choose the zip you got from Garlic Save Manager\n"
                                       "(for example PPSA38500_saves_dec.zip, usually in your Downloads).", parent=self.root)
                continue
            self.ps5.set(os.path.normpath(p))
            self.settings["ps5_dir"] = os.path.dirname(p)
            save_settings(self.settings)
            return True

    def pick_dest(self):
        start = os.path.dirname(self.dest.get()) if self.dest.get() else (
            self.settings.get("dest_dir") or os.path.expanduser("~\\Downloads"))
        p = filedialog.asksaveasfilename(
            parent=self.root, title="Step 3 of 3: save the new PS5 save as...",
            initialdir=start, initialfile=rev.OUT_NAME, defaultextension=".zip",
            filetypes=[("Zip files", "*.zip")])
        if p:
            if not p.lower().endswith(".zip"):
                p += ".zip"
            self.dest.set(os.path.normpath(p))
            self.settings["dest_dir"] = os.path.dirname(self.dest.get())
            save_settings(self.settings)
        return bool(p)

    def start(self):
        if self.busy:
            return
        if not self.source_text.get():
            messagebox.showinfo(APP_NAME, "No Victory saves on this PC: choose a zip made by F1 > EXPORT SAVE (step 1).",
                                parent=self.root)
            return
        if not self.ps5.get():
            messagebox.showinfo(APP_NAME, "Choose your decrypted PS5 save zip (step 2).", parent=self.root)
            return
        if not self.dest.get():
            messagebox.showinfo(APP_NAME, "Choose where to save the new zip (step 3).", parent=self.root)
            return
        self.busy = True
        self.go.state(["disabled"])
        self.open_btn.state(["disabled"])
        self.status.set("Converting, please wait...")
        threading.Thread(target=self.work, args=(self.ps5.get(), self.source or "-", self.dest.get()), daemon=True).start()

    def work(self, ps5, source, dest):
        put = lambda m: self.q.put(("log", m))
        try:
            out, n, skipped = rev.run(ps5, source, dest, log=put)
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
        msg = ("Done! %d save(s) converted.\n\nYour PS5 save (still decrypted):\n%s\n\n"
               "Next:\n1. Keep a copy of your original PS5 save, just in case.\n"
               "2. Encrypt this zip with Garlic Save Manager (the same way you decrypted it).\n"
               "3. Put it back on your PS5." % (n, self.out_path))
        if skipped:
            msg += "\n\nSkipped (see the messages): " + ", ".join(skipped)
        messagebox.showinfo(APP_NAME, msg, parent=self.root)

    def open_folder(self):
        if self.out_path and os.path.exists(self.out_path):
            subprocess.Popen(["explorer", "/select,", self.out_path])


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
    root = tk.Tk()
    App(root)
    root.mainloop()


if __name__ == "__main__":
    main(sys.argv)
