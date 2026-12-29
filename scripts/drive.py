#!/usr/bin/env python3
"""Run the real game in a pseudo-terminal, press keys and check the screen.

A tmux-free way to verify a change end to end: it needs only Python 3 (standard
library) and, for PNG screenshots, a Chrome or Chromium install.

    FX=$(mktemp -d)
    QUEST_DIR=$FX ./target/debug/mkstate midgame --name Hero
    scripts/drive.py --saves "$FX" ./target/debug/quest -- \\
        wait:Hero key:Enter key:Enter key:g \\
        wait:"Stormglass Exchange" expect:"Storm Lure" shot:/tmp/exchange.png

Steps run in order. The first one that fails prints the screen and exits 1.

    key:NAME[*N]   press a key: a character, or Enter, Esc, Up, Down, Left,
                   Right, Tab, BackTab, Backspace, Space. *N repeats it
    type:TEXT      type each character of TEXT
    wait:TEXT      wait until a row contains TEXT (see --timeout)
    gone:TEXT      wait until no row contains TEXT
    expect:TEXT    fail unless a row contains TEXT now
    absent:TEXT    fail if a row contains TEXT now
    opened:TEXT    wait until the game has opened a link containing TEXT
    sleep:SECONDS  let the game run
    print:         print the screen
    shot:PATH      save the screen: .png in color, .ansi with colors, else text
    exit:          wait for the game to quit by itself, and check it succeeded

--saves is required, and the real save folder is refused, so a check can never
touch a player's progress. Links the game opens and text it copies go to
stand-ins, so a check can't open a browser window or replace the clipboard
either. The game is stopped when the steps end.
"""

import argparse
import codecs
import fcntl
import os
import pty
import re
import select
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time

sys.dont_write_bytecode = True  # keep scripts/ free of __pycache__
from ansi2html import char_width  # noqa: E402

KEYS = {
    "Enter": "\r", "Esc": "\x1b", "Tab": "\t", "BackTab": "\x1b[Z",
    "Backspace": "\x7f", "Space": " ", "Up": "\x1b[A", "Down": "\x1b[B",
    "Right": "\x1b[C", "Left": "\x1b[D",
}
VERBS = ("key", "type", "wait", "gone", "expect", "absent", "opened", "sleep", "print", "shot",
         "exit")
# What the game runs to open a link or fill the clipboard on macOS, Linux and WSL.
LINK_COMMANDS = ("open", "xdg-open", "wslview")
CLIPBOARD_COMMANDS = ("pbcopy", "xclip", "clip.exe")
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))

# One escape sequence: CSI, OSC, charset selection, or a two-character escape.
ESCAPE = re.compile(
    r"\x1b(?:\[([0-9;:?<>=]*)[ -/]*([@-~])|\][^\x07\x1b]*(?:\x07|\x1b\\)|[()][A-Za-z0-9]|[^\[\]()])"
)


class StepFailed(Exception):
    pass


class Screen:
    """The subset of a terminal that crossterm and ratatui use."""

    def __init__(self, cols, rows):
        self.cols, self.rows = cols, rows
        self.row = self.col = 0
        self.sgr = ()
        self.pending = ""
        self.replies = []
        self.clear()

    def clear(self):
        self.cells = [[(" ", ())] * self.cols for _ in range(self.rows)]

    def feed(self, text):
        text = self.pending + text
        self.pending = ""
        pos = 0
        while pos < len(text):
            ch = text[pos]
            if ch == "\x1b":
                match = ESCAPE.match(text, pos)
                if not match:
                    self.pending = text[pos:]  # split across two reads
                    return
                if match.group(2):
                    self._csi(match.group(1), match.group(2))
                pos = match.end()
                continue
            pos += 1
            if ch == "\r":
                self.col = 0
            elif ch == "\n":
                if self.row == self.rows - 1:
                    self.cells.pop(0)
                    self.cells.append([(" ", ())] * self.cols)
                else:
                    self.row += 1
            elif ch == "\b":
                self.col = max(0, self.col - 1)
            elif ch >= " ":
                self._put(ch)

    def _put(self, ch):
        line = self.cells[self.row]
        width = char_width(ch)
        if width == 0:
            # Joins the character before it. An emoji selector makes it wide.
            at = self.col - 1
            while at > 0 and line[at][0] == "":
                at -= 1
            if at >= 0:
                line[at] = (line[at][0] + ch, line[at][1])
                if ch == "\ufe0f" and at + 1 == self.col < self.cols:
                    line[self.col] = ("", line[at][1])
                    self.col += 1
            return
        if self.col + width > self.cols:
            return
        for at in range(self.col, self.col + width):
            self._split_wide(line, at)
        line[self.col] = (ch, self.sgr)
        if width == 2:
            line[self.col + 1] = ("", self.sgr)
        self.col += width

    def _split_wide(self, line, at):
        """Overwriting either half of a wide character blanks the other half."""
        if line[at][0] == "" and at > 0:
            line[at - 1] = (" ", line[at - 1][1])
        if at + 1 < self.cols and line[at + 1][0] == "":
            line[at + 1] = (" ", line[at + 1][1])

    def _csi(self, raw, final):
        if final == "m":
            self._set_sgr(raw)
            return
        if raw[:1] in ("?", ">", "<", "="):
            if raw == "?1049" and final in "hl":
                self.clear()
            return
        nums = [int(n) if n.isdigit() else 0 for n in raw.split(";")] if raw else [0]
        n = max(1, nums[0])
        if final in "Hf":
            self.row = min(self.rows, n) - 1
            self.col = min(self.cols, max(1, nums[1] if len(nums) > 1 else 1)) - 1
        elif final == "A":
            self.row = max(0, self.row - n)
        elif final == "B":
            self.row = min(self.rows - 1, self.row + n)
        elif final == "C":
            self.col = min(self.cols - 1, self.col + n)
        elif final == "D":
            self.col = max(0, self.col - n)
        elif final == "G":
            self.col = min(self.cols, n) - 1
        elif final == "d":
            self.row = min(self.rows, n) - 1
        elif final == "J":
            if nums[0] >= 2:
                self.clear()
            else:
                self._erase(self.row, *((0, self.col + 1) if nums[0] else (self.col, self.cols)))
                for row in range(0, self.row) if nums[0] else range(self.row + 1, self.rows):
                    self._erase(row, 0, self.cols)
        elif final == "K":
            spans = {0: (self.col, self.cols), 1: (0, self.col + 1), 2: (0, self.cols)}
            self._erase(self.row, *spans.get(nums[0], (0, 0)))
        elif final == "n" and nums[0] == 6:
            self.replies.append(f"\x1b[{self.row + 1};{self.col + 1}R")
        elif final == "c":
            self.replies.append("\x1b[?1;2c")

    def _erase(self, row, start, end):
        for col in range(start, min(end, self.cols)):
            self.cells[row][col] = (" ", self.sgr)

    def _set_sgr(self, raw):
        codes = raw.replace(":", ";").split(";") if raw else ["0"]
        i = 0
        while i < len(codes):
            code = codes[i] or "0"
            if code in ("38", "48") and i + 1 < len(codes):
                size = 5 if codes[i + 1] == "2" else 3
                self._pen(code, ";".join(codes[i:i + size]))
                i += size
                continue
            n = int(code)
            if n == 0:
                self.sgr = ()
            elif n in (39, 49):
                self._pen(str(n - 1), None)
            elif 30 <= n <= 37 or 90 <= n <= 97:
                self._pen("38", code)
            elif 40 <= n <= 47 or 100 <= n <= 107:
                self._pen("48", code)
            elif n == 22:
                self._pen("1", None)
                self._pen("2", None)
            elif 23 <= n <= 29:
                self._pen(str(n - 20), None)
            elif 1 <= n <= 9:
                self._pen(code, code)
            i += 1

    def _pen(self, slot, value):
        kept = tuple(item for item in self.sgr if item[0] != slot)
        self.sgr = kept + (((slot, value),) if value else ())

    def lines(self):
        return ["".join(ch for ch, _ in line).rstrip() for line in self.cells]

    def ansi(self):
        out = []
        for line in self.cells:
            pen, parts = None, []
            for ch, sgr in line:
                if sgr != pen:
                    parts.append("\x1b[" + ";".join(["0"] + [v for _, v in sgr]) + "m")
                    pen = sgr
                parts.append(ch)
            out.append("".join(parts) + "\x1b[0m")
        return "\n".join(out)


class Desktop:
    """Stand-ins for the browser and clipboard, put first on the game's PATH."""

    def __init__(self):
        self.folder = tempfile.mkdtemp(prefix="quest-desktop-")
        self.path = self.folder + os.pathsep + os.environ.get("PATH", os.defpath)
        for name in LINK_COMMANDS:
            self._write(name, """printf '%s\\n' "$1" >> "${0%/*}/links" """)
        for name in CLIPBOARD_COMMANDS:
            self._write(name, "cat > /dev/null")

    def _write(self, name, script):
        path = os.path.join(self.folder, name)
        with open(path, "w", encoding="utf-8") as out:
            out.write(f"#!/bin/sh\n{script.strip()}\n")
        os.chmod(path, 0o755)

    def opened(self):
        try:
            with open(os.path.join(self.folder, "links"), encoding="utf-8") as links:
                return links.read().splitlines()
        except FileNotFoundError:
            return []

    def remove(self):
        shutil.rmtree(self.folder, ignore_errors=True)


class Game:
    def __init__(self, command, saves, cols, rows, timeout, key_delay):
        self.screen = Screen(cols, rows)
        self.desktop = Desktop()
        self.timeout, self.key_delay = timeout, key_delay
        self.decoder = codecs.getincrementaldecoder("utf-8")("replace")
        self.status = None
        self.eof = False
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.environ.update(QUEST_DIR=saves, TERM="xterm-256color", COLORTERM="truecolor",
                              PATH=self.desktop.path)
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
            try:
                os.execvp(command[0], command)
            except OSError as error:
                print(f"cannot run {command[0]}: {error}")
                os._exit(127)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))

    def pump(self, seconds, until=None):
        """Read output for `seconds`, or until `until()` is true."""
        deadline = time.monotonic() + seconds
        while True:
            # EOF stays readable even if the child is still running. Check
            # once more after the last sleep before declaring a timeout.
            if self.eof and self.status is None:
                pid, status = os.waitpid(self.pid, os.WNOHANG)
                if pid:
                    self.status = status
            if until and until():
                return True
            left = deadline - time.monotonic()
            if left <= 0:
                return False
            if self.status is not None:
                time.sleep(min(left, 0.05))
                return bool(until and until())
            if self.eof:
                time.sleep(min(left, 0.05))
                continue
            if select.select([self.fd], [], [], min(left, 0.1))[0]:
                try:
                    data = os.read(self.fd, 65536)
                except OSError:  # Linux reports the closed terminal this way
                    data = b""
                if not data:
                    self.eof = True
                    continue
                self.screen.feed(self.decoder.decode(data))
                while self.screen.replies:
                    os.write(self.fd, self.screen.replies.pop(0).encode())

    def send(self, text):
        if self.status is not None:
            raise StepFailed("the game has already exited")
        if self.eof:
            raise StepFailed("the game closed its terminal")
        os.write(self.fd, text.encode())
        self.pump(self.key_delay)

    def has(self, text):
        return any(text in line for line in self.screen.lines())

    def run(self, step):
        verb, _, arg = step.partition(":")
        if verb == "key":
            name, star, count = arg.rpartition("*")
            if not (star and name and count.isdigit()):
                name, count = arg, "1"
            if name not in KEYS and len(name) != 1:
                raise StepFailed(f"unknown key {name!r}")
            for _ in range(int(count)):
                self.send(KEYS.get(name, name))
        elif verb == "type":
            for ch in arg:
                self.send(ch)
        elif verb == "wait":
            if not self.pump(self.timeout, lambda: self.has(arg)):
                raise StepFailed(f"did not appear within {self.timeout:g}s")
        elif verb == "gone":
            if not self.pump(self.timeout, lambda: not self.has(arg)):
                raise StepFailed(f"still on screen after {self.timeout:g}s")
        elif verb == "expect":
            if not self.has(arg):
                raise StepFailed("not on screen")
        elif verb == "absent":
            if self.has(arg):
                raise StepFailed("is on screen")
        elif verb == "opened":
            if not self.pump(self.timeout, lambda: any(arg in link for link in self.desktop.opened())):
                links = ", ".join(self.desktop.opened()) or "none"
                raise StepFailed(f"not opened within {self.timeout:g}s; links opened: {links}")
        elif verb == "sleep":
            self.pump(float(arg))
        elif verb == "print":
            print("\n".join(self.screen.lines()))
        elif verb == "shot":
            self.save(arg)
        elif verb == "exit":
            self.pump(self.timeout, lambda: self.status is not None)
            if self.status is None:
                raise StepFailed(f"still running after {self.timeout:g}s")
            if self.status != 0:
                raise StepFailed(f"the game failed (wait status {self.status})")
        if self.status is not None and verb in ("key", "type", "sleep") and self.status != 0:
            raise StepFailed(f"the game stopped (wait status {self.status})")

    def save(self, path):
        folder = os.path.dirname(os.path.abspath(path))
        os.makedirs(folder, exist_ok=True)
        if not path.endswith(".png"):
            text = self.screen.ansi() if path.endswith(".ansi") else "\n".join(self.screen.lines())
            with open(path, "w", encoding="utf-8") as out:
                out.write(text + "\n")
            return
        with tempfile.NamedTemporaryFile("w", suffix=".ansi", encoding="utf-8") as ansi:
            ansi.write(self.screen.ansi())
            ansi.flush()
            size = f"{self.screen.cols}x{self.screen.rows}"
            shot = subprocess.run(
                [os.path.join(SCRIPT_DIR, "screenshot.sh"), "--ansi", ansi.name, size, path],
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True,
            )
        if shot.returncode != 0:
            raise StepFailed(f"screenshot failed: {shot.stdout.strip()}")

    def stop(self):
        for sig in (signal.SIGTERM, signal.SIGKILL):
            if self.status is not None:
                break
            os.kill(self.pid, sig)
            for _ in range(20):
                pid, status = os.waitpid(self.pid, os.WNOHANG)
                if pid:
                    self.status = status
                    break
                time.sleep(0.05)
        os.close(self.fd)
        self.desktop.remove()


def self_test():
    s = Screen(10, 3)
    s.feed("\x1b[2;3Hhi\x1b[1;1Htop")
    assert s.lines() == ["top", "  hi", ""], s.lines()
    # A sequence split between two reads is held back, not printed.
    s.feed("\x1b[3;")
    s.feed("1Hend")
    assert s.lines()[2] == "end", s.lines()
    # Wide characters take two cells, and half-overwriting one removes it.
    s.feed("\x1b[1;1H\x1b[2K\u26a1x")
    assert s.lines()[0] == "\u26a1x" and s.cells[0][1][0] == "", s.cells[0]
    s.feed("\x1b[1;2Hy")
    assert s.lines()[0] == " yx", s.lines()
    # An emoji selector widens a narrow character, as ratatui assumes.
    s.feed("\x1b[1;1H\x1b[2K\u2694\ufe0f\x1b[1;3Hz")
    assert s.lines()[0] == "\u2694\ufe0fz", s.lines()
    # Colors survive, and are dropped by the matching reset codes.
    s.feed("\x1b[1;1H\x1b[2K\x1b[1;38;2;1;2;3mA\x1b[22;39mB\x1b[0m")
    assert s.cells[0][0][1] == (("1", "1"), ("38", "38;2;1;2;3")), s.cells[0][0]
    assert s.cells[0][1][1] == (), s.cells[0][1]
    assert "\x1b[0;1;38;2;1;2;3mA" in s.ansi(), s.ansi()
    # Erase to end of screen, and answer a cursor position request.
    s.feed("\x1b[2;1H\x1b[0J\x1b[6n")
    assert s.lines()[1:] == ["", ""] and s.replies == ["\x1b[2;1R"], (s.lines(), s.replies)

    # A real child process: input, waiting, failing checks and exit status.
    def play(script, *steps):
        game = Game(["/bin/sh", "-c", script], tempfile.gettempdir(), 40, 5, 2, 0.1)
        try:
            for step in steps:
                game.run(step)
        finally:
            game.stop()

    play("read x; echo got-$x", "type:abc", "key:Enter", "wait:got-abc", "absent:nope", "exit:")
    # Opens a link only if the stand-ins come first, so this can't open a window.
    first = "case ${PATH%%:*} in */quest-desktop-*) "
    play(first + "open 'https://example.com/a?b=c%20d';; esac", "opened:example.com/a?b=c%20d", "exit:")
    play(first + "echo hi | pbcopy && echo copied;; esac", "wait:copied", "exit:")
    for script, step in [("sleep 5", "expect:nope"), ("exit 3", "exit:"), ("echo a; sleep 5", "gone:a"),
                         ("sleep 5", "opened:example.com")]:
        try:
            play(script, "sleep:0.3", step)
        except StepFailed:
            continue
        raise AssertionError(f"{step} should have failed for {script!r}")

    # Wait for EOF before starting the step, so startup cannot cause a false pass.
    # A finite sleep also bounds the test if pump regresses to a blocking wait.
    child = "import os, time; os.closerange(0, 3); time.sleep(5)"
    with tempfile.TemporaryDirectory() as saves:
        game = Game([sys.executable, "-c", child], saves, 40, 5, 0.1, 0.1)
        try:
            assert select.select([game.fd], [], [], 5)[0], "child did not close its terminal"
            try:
                game.run("exit:")
            except StepFailed as error:
                assert "still running" in str(error), error
            else:
                raise AssertionError("exit succeeded after the deadline")
            assert game.status is None
        finally:
            game.stop()
        assert os.WIFSIGNALED(game.status), game.status
    print("drive self-test passed")


def main():
    argv = sys.argv[1:]
    if argv == ["--self-test"]:
        self_test()
        return
    split = argv.index("--") if "--" in argv else len(argv)
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter,
        usage="drive.py --saves DIR [options] GAME [ARGS...] -- STEP...",
    )
    parser.add_argument("--saves", required=True, help="isolated save folder (QUEST_DIR)")
    parser.add_argument("--size", default="160x45", help="terminal size (default 160x45)")
    parser.add_argument("--timeout", type=float, default=10, help="seconds for wait, gone and exit")
    parser.add_argument("--key-delay", type=float, default=0.3, help="seconds to run after a key")
    parser.add_argument("game", nargs=argparse.REMAINDER, metavar="GAME")
    args = parser.parse_args(argv[:split])
    steps = argv[split + 1:]

    saves = os.path.realpath(args.saves)
    if saves == os.path.realpath(os.path.expanduser("~/.quest")):
        parser.error("--saves is the real save folder; use a copy or a temporary folder")
    if not os.path.isdir(saves):
        parser.error(f"--saves folder does not exist: {args.saves}")
    if not args.game or not steps:
        parser.error("give a game command, then --, then at least one step")
    for step in steps:
        if ":" not in step or step.partition(":")[0] not in VERBS:
            parser.error(f"unknown step {step!r}; steps are {', '.join(VERBS)}")
    cols, rows = (int(n) for n in args.size.split("x"))

    game = Game(args.game, saves, cols, rows, args.timeout, args.key_delay)
    try:
        for number, step in enumerate(steps, 1):
            try:
                game.run(step)
            except StepFailed as failure:
                print("\n".join(game.screen.lines()))
                print(f"FAILED step {number}, {step}: {failure}", file=sys.stderr)
                sys.exit(1)
            print(f"ok  {step}")
    finally:
        game.stop()


if __name__ == "__main__":
    main()
