"""Shared Qt (PySide6) look and building blocks for both apps.

Both windows are built the same way: a header, numbered step cards (each with a file or folder and a
"Choose..." button), an optional warning banner, one big Convert button, a result card, and the
detailed log behind "Show details". The conversion runs in a background thread.
"""
import json
import os
import subprocess
import traceback

from PySide6.QtCore import QThread, Qt, QTimer, Signal
from PySide6.QtGui import QFont
from PySide6.QtWidgets import (QApplication, QFileDialog, QFrame, QHBoxLayout, QLabel, QLineEdit,
                               QMessageBox, QPlainTextEdit, QProgressBar, QPushButton, QScrollArea,
                               QSizePolicy, QVBoxLayout, QWidget)

FIXED_HEIGHT = (QSizePolicy.Preferred, QSizePolicy.Fixed)   # cards never get squashed

import ps5_to_victory as core

STYLE = """
* { font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif; font-size: 10pt; color: #E6E9EF; }
QWidget#Root, QWidget#Content { background: #0E1116; }
QScrollArea { background: transparent; border: none; }
QLabel { background: transparent; }
QLabel#Title { font-size: 19pt; font-weight: 600; color: #F4F6FA; }
QLabel#Subtitle { color: #98A2B3; font-size: 10.5pt; }
QLabel#Chip { background: #1C2230; color: #9DB4FF; border: 1px solid #2A3550; border-radius: 10px;
              padding: 2px 10px; font-size: 9pt; font-weight: 600; }

QFrame#Card { background: #161A22; border: 1px solid #252B37; border-radius: 14px; }
QFrame#Card[done="true"] { border: 1px solid #2D6A4D; }
QLabel#Badge { background: #232A36; color: #C8D0DC; border-radius: 15px; font-weight: 700; }
QLabel#Badge[done="true"] { background: #22895A; color: #FFFFFF; }
QLabel#StepTitle { font-size: 11pt; font-weight: 600; color: #F1F3F7; }
QLabel#Hint { color: #8B95A5; }

QLineEdit { background: #0F1218; border: 1px solid #252B37; border-radius: 8px; padding: 7px 10px;
            color: #C9D1DD; selection-background-color: #3B6FF5; }
QLineEdit[empty="true"] { color: #5F6878; font-style: italic; }

QPushButton { background: #222936; border: 1px solid #2E3646; border-radius: 8px; padding: 7px 16px; }
QPushButton:hover { background: #2A3242; border-color: #3A4458; }
QPushButton:pressed { background: #1D232E; }
QPushButton:disabled { color: #5D6675; background: #1A1F28; border-color: #222833; }
QPushButton#Primary { background: qlineargradient(x1:0, y1:0, x2:1, y2:0, stop:0 #4F7CFF, stop:1 #7B5CFF);
                      border: none; color: #FFFFFF; font-size: 11.5pt; font-weight: 600; padding: 13px;
                      border-radius: 11px; }
QPushButton#Primary:hover { background: qlineargradient(x1:0, y1:0, x2:1, y2:0, stop:0 #6390FF, stop:1 #8D72FF); }
QPushButton#Primary:pressed { background: qlineargradient(x1:0, y1:0, x2:1, y2:0, stop:0 #4268DD, stop:1 #6A4EE0); }
QPushButton#Primary:disabled { background: #252C3A; color: #7D8696; }
QPushButton#Link { background: transparent; border: none; color: #8FB0FF; padding: 2px 0; text-align: left; }
QPushButton#Link:hover { color: #B4CBFF; }

QProgressBar { background: #1A1F28; border: none; border-radius: 3px; max-height: 6px; min-height: 6px; }
QProgressBar::chunk { background: qlineargradient(x1:0, y1:0, x2:1, y2:0, stop:0 #4F7CFF, stop:1 #7B5CFF);
                      border-radius: 3px; }

QPlainTextEdit { background: #0B0E13; border: 1px solid #222833; border-radius: 10px; padding: 6px;
                 font-family: "Cascadia Mono", Consolas, monospace; font-size: 9pt; color: #B8C1CF; }

QFrame#Banner { background: #2A2112; border: 1px solid #7A5A1A; border-radius: 12px; }
QLabel#BannerTitle { color: #FFCF70; font-weight: 700; font-size: 10.5pt; }
QLabel#BannerText { color: #E9C88A; }

QFrame#Result { background: #11241B; border: 1px solid #1F6B47; border-radius: 14px; }
QFrame#Result[error="true"] { background: #2A1517; border: 1px solid #7A2F36; }
QLabel#ResultTitle { font-size: 12pt; font-weight: 600; color: #7CE3AE; }
QLabel#ResultTitle[error="true"] { color: #FF9AA2; }
QLabel#ResultPath { color: #D7DDE7; }
QLabel#ResultNext { color: #A9B3C2; }

QScrollBar:vertical { background: transparent; width: 10px; margin: 4px; }
QScrollBar::handle:vertical { background: #2B3240; border-radius: 4px; min-height: 30px; }
QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical { height: 0; }
QToolTip { background: #1B202A; color: #E6E9EF; border: 1px solid #2E3646; padding: 4px 6px; }
QMessageBox { background: #161A22; }
QMessageBox QLabel { color: #E6E9EF; }
"""


# ----------------------------------------------------------------------------------------------
# Settings, dialogs (kept as plain functions so they are easy to replace in tests)
# ----------------------------------------------------------------------------------------------
def settings_path(name):
    return os.path.join(os.environ.get("LOCALAPPDATA") or core.HERE, "gta6-ps5-to-victory", name)


def load_settings(name):
    try:
        with open(settings_path(name), "r", encoding="utf-8") as f:
            return json.load(f)
    except Exception:
        return {}


def save_settings(name, data):
    try:
        os.makedirs(os.path.dirname(settings_path(name)), exist_ok=True)
        with open(settings_path(name), "w", encoding="utf-8") as f:
            json.dump(data, f)
    except Exception:
        pass


def ask_open_zip(parent, title, start):
    path, _ = QFileDialog.getOpenFileName(parent, title, start or "", "Zip files (*.zip);;All files (*.*)")
    return os.path.normpath(path) if path else ""


def ask_folder(parent, title, start):
    path = QFileDialog.getExistingDirectory(parent, title, start or "")
    return os.path.normpath(path) if path else ""


def ask_save_zip(parent, title, start_file):
    path, _ = QFileDialog.getSaveFileName(parent, title, start_file or "", "Zip files (*.zip)")
    if path and not path.lower().endswith(".zip"):
        path += ".zip"
    return os.path.normpath(path) if path else ""


def warn(parent, title, text):
    QMessageBox.warning(parent, title, text)


def downloads():
    return os.path.join(os.path.expanduser("~"), "Downloads")


def repolish(widget):
    widget.style().unpolish(widget)
    widget.style().polish(widget)
    widget.update()


# ----------------------------------------------------------------------------------------------
# Building blocks
# ----------------------------------------------------------------------------------------------
class Worker(QThread):
    """Runs one conversion off the window's thread, streaming its log lines."""
    line = Signal(str)
    done = Signal(bool, object)

    def __init__(self, job):
        super().__init__()
        self.job = job

    def run(self):
        try:
            self.done.emit(True, self.job(self.line.emit))
        except core.UserError as e:
            self.done.emit(False, str(e))
        except Exception as e:
            self.line.emit(traceback.format_exc())
            self.done.emit(False, "Something went wrong: %s" % e)


class StepCard(QFrame):
    """A numbered step: title, hint, the chosen file/folder and a Choose... button."""

    def __init__(self, number, title, hint, on_choose, button_text="Choose..."):
        super().__init__()
        self.setObjectName("Card")
        self.setSizePolicy(*FIXED_HEIGHT)
        self.number = number
        lay = QHBoxLayout(self)
        lay.setContentsMargins(16, 14, 16, 14)
        lay.setSpacing(14)

        self.badge = QLabel(str(number))
        self.badge.setObjectName("Badge")
        self.badge.setFixedSize(30, 30)
        self.badge.setAlignment(Qt.AlignCenter)
        lay.addWidget(self.badge, 0, Qt.AlignTop)

        col = QVBoxLayout()
        col.setSpacing(4)
        t = QLabel(title)
        t.setObjectName("StepTitle")
        h = QLabel(hint)
        h.setObjectName("Hint")
        h.setWordWrap(True)
        row = QHBoxLayout()
        row.setSpacing(8)
        self.field = QLineEdit()
        self.field.setReadOnly(True)
        self.field.setPlaceholderText("Not chosen yet")
        self.button = QPushButton(button_text)
        self.button.setCursor(Qt.PointingHandCursor)
        self.button.clicked.connect(on_choose)
        row.addWidget(self.field, 1)
        row.addWidget(self.button)
        col.addWidget(t)
        col.addWidget(h)
        col.addSpacing(4)
        col.addLayout(row)
        lay.addLayout(col, 1)
        self.set_path("")

    def set_path(self, text):
        text = os.path.normpath(text) if text else ""
        self.field.setText(text)
        self.field.setToolTip(text)
        self.field.setCursorPosition(0)
        done = bool(text)
        self.setProperty("done", done)
        self.badge.setProperty("done", done)
        self.badge.setText("✓" if done else str(self.number))
        repolish(self)
        repolish(self.badge)


class BaseWindow(QWidget):
    """The shared window. Subclasses add steps, then implement first_run, ready, job and success."""

    def __init__(self, window_title, title, subtitle, chip, settings_name):
        super().__init__()
        self.settings_name = settings_name
        self.settings = load_settings(settings_name)
        self.worker = None
        self.out_path = None
        self.setObjectName("Root")
        self.setWindowTitle(window_title)
        self.setMinimumSize(760, 560)
        self.resize(820, 700)
        self.setAcceptDrops(True)

        outer = QVBoxLayout(self)
        outer.setContentsMargins(0, 0, 0, 0)
        self.scroll = QScrollArea()
        self.scroll.setWidgetResizable(True)
        self.scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        content = QWidget()
        content.setObjectName("Content")
        self.scroll.setWidget(content)
        outer.addWidget(self.scroll)

        self.root = QVBoxLayout(content)
        self.root.setContentsMargins(26, 22, 26, 22)
        self.root.setSpacing(12)

        head = QHBoxLayout()
        txt = QVBoxLayout()
        txt.setSpacing(2)
        t = QLabel(title)
        t.setObjectName("Title")
        s = QLabel(subtitle)
        s.setObjectName("Subtitle")
        s.setWordWrap(True)
        txt.addWidget(t)
        txt.addWidget(s)
        head.addLayout(txt, 1)
        c = QLabel(chip)
        c.setObjectName("Chip")
        head.addWidget(c, 0, Qt.AlignTop)
        self.root.addLayout(head)
        self.root.addSpacing(4)

        self.steps_box = QVBoxLayout()
        self.steps_box.setSpacing(10)
        self.root.addLayout(self.steps_box)

    # -- building ---------------------------------------------------------------------------------
    def add_banner(self, title, text):
        b = QFrame()
        b.setObjectName("Banner")
        b.setSizePolicy(*FIXED_HEIGHT)
        lay = QVBoxLayout(b)
        lay.setContentsMargins(16, 12, 16, 12)
        lay.setSpacing(3)
        t = QLabel(title)
        t.setObjectName("BannerTitle")
        x = QLabel(text)
        x.setObjectName("BannerText")
        x.setWordWrap(True)
        lay.addWidget(t)
        lay.addWidget(x)
        self.root.insertWidget(1, b)
        return b

    def add_step(self, number, title, hint, on_choose, button_text="Choose..."):
        card = StepCard(number, title, hint, on_choose, button_text)
        self.steps_box.addWidget(card)
        return card

    def finish_layout(self, button_text):
        self.go_text = button_text
        self.go = QPushButton(button_text)
        self.go.setObjectName("Primary")
        self.go.setCursor(Qt.PointingHandCursor)
        self.go.clicked.connect(self.start)
        self.root.addSpacing(2)
        self.root.addWidget(self.go)

        self.progress = QProgressBar()
        self.progress.setRange(0, 0)
        self.progress.setTextVisible(False)
        self.progress.hide()
        self.root.addWidget(self.progress)

        self.result = QFrame()
        self.result.setObjectName("Result")
        self.result.setSizePolicy(*FIXED_HEIGHT)
        rl = QVBoxLayout(self.result)
        rl.setContentsMargins(18, 14, 18, 14)
        rl.setSpacing(6)
        self.result_title = QLabel()
        self.result_title.setObjectName("ResultTitle")
        self.result_path = QLabel()
        self.result_path.setObjectName("ResultPath")
        self.result_path.setWordWrap(True)
        self.result_path.setTextInteractionFlags(Qt.TextSelectableByMouse)
        self.result_next = QLabel()
        self.result_next.setObjectName("ResultNext")
        self.result_next.setWordWrap(True)
        self.result_next.setTextFormat(Qt.RichText)
        btns = QHBoxLayout()
        self.open_btn = QPushButton("Open folder")
        self.open_btn.setCursor(Qt.PointingHandCursor)
        self.open_btn.clicked.connect(self.open_folder)
        btns.addWidget(self.open_btn)
        btns.addStretch(1)
        rl.addWidget(self.result_title)
        rl.addWidget(self.result_path)
        rl.addWidget(self.result_next)
        rl.addLayout(btns)
        self.result.hide()
        self.root.addWidget(self.result)

        self.toggle = QPushButton("Show details ▾")
        self.toggle.setObjectName("Link")
        self.toggle.setCursor(Qt.PointingHandCursor)
        self.toggle.clicked.connect(lambda: self.show_details(not self.log_box.isVisible()))
        self.root.addWidget(self.toggle, 0, Qt.AlignLeft)
        self.log_box = QPlainTextEdit()
        self.log_box.setReadOnly(True)
        self.log_box.setMinimumHeight(170)
        self.log_box.hide()
        self.root.addWidget(self.log_box, 1)
        self.root.addStretch(0)
        QTimer.singleShot(250, lambda: self.first_run())    # looked up late, so it can be replaced

    # -- helpers -----------------------------------------------------------------------------------
    def save(self):
        save_settings(self.settings_name, self.settings)

    def log(self, text):
        self.log_box.appendPlainText(text)

    def show_details(self, on):
        self.log_box.setVisible(on)
        self.toggle.setText("Hide details ▴" if on else "Show details ▾")
        if on:
            QTimer.singleShot(50, lambda: self.scroll.ensureWidgetVisible(self.log_box, 0, 0))

    def open_folder(self):
        if self.out_path and os.path.exists(self.out_path):
            subprocess.Popen(["explorer", "/select,", self.out_path])

    def dragEnterEvent(self, e):
        if e.mimeData().hasUrls():
            e.acceptProposedAction()

    def dropEvent(self, e):
        urls = [u.toLocalFile() for u in e.mimeData().urls() if u.isLocalFile()]
        if urls and not self.worker:
            self.on_drop(os.path.normpath(urls[0]))

    # -- conversion ---------------------------------------------------------------------------------
    def start(self):
        if self.worker:
            return
        missing = self.ready()
        if missing:
            warn(self, self.windowTitle(), missing)
            return
        self.result.hide()
        self.log_box.clear()
        self.go.setEnabled(False)
        self.go.setText("Converting...")
        self.progress.show()
        self.worker = Worker(self.job)
        self.worker.line.connect(self.log)
        self.worker.done.connect(self.finished)
        self.worker.start()

    def finished(self, ok, info):
        self.worker = None
        self.progress.hide()
        self.go.setEnabled(True)
        self.go.setText(self.go_text)
        for w in (self.result, self.result_title):
            w.setProperty("error", not ok)
            repolish(w)
        if ok:
            self.success(info)
        else:
            self.out_path = None
            self.result_title.setText("Couldn't convert")
            self.result_path.setText(info)
            self.result_next.setText("")
            self.open_btn.hide()
            self.show_details(True)
        self.result.show()
        QTimer.singleShot(50, lambda: self.scroll.ensureWidgetVisible(self.result, 0, 20))

    def show_success(self, title, path, next_html):
        path = os.path.normpath(path)
        self.out_path = path
        self.result_title.setText(title)
        self.result_path.setText(path)
        self.result_next.setText(next_html)
        self.open_btn.show()

    # -- to implement -----------------------------------------------------------------------------
    go_text = "Convert"

    def first_run(self):
        pass

    def ready(self):
        """None when everything is chosen, otherwise a message saying what's missing."""
        return None

    def job(self, log):
        raise NotImplementedError

    def success(self, result):
        pass

    def on_drop(self, path):
        pass


def make_app():
    app = QApplication.instance() or QApplication([])
    app.setStyle("Fusion")
    app.setFont(QFont("Segoe UI", 10))
    app.setStyleSheet(STYLE)
    return app
