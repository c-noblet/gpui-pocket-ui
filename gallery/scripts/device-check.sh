#!/usr/bin/env bash
# Opens each page of the installed gallery by its link and checks its accessibility
# tree on the device named by ANDROID_SERIAL.
#
# Usage: ANDROID_SERIAL=<serial> gallery/scripts/device-check.sh [page...]
#   page   a slug of gallery/src/screens/mod.rs (default: every page)
#   TREE=1 also prints the nodes read on each page
#
# Checked on each page: every control has a name and a role, targets are at least
# 48 dp, the controls that change a state change it in the tree, and the log holds
# no crash. It needs adb and python3. It does not unlock the device and only
# touches the gallery.
set -euo pipefail

: "${ANDROID_SERIAL:?set ANDROID_SERIAL to the device to check}"
export ANDROID_SERIAL
repo=$(cd "$(dirname "$0")/../.." && pwd)

GALLERY_ROUTER=$repo/gallery/src/screens/mod.rs exec python3 -I - "$@" <<'PY'
import os
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

ID = "io.github.c_noblet.gpui_pocket_ui.gallery"
ACTIVITY = ID + "/io.github.c_noblet.gpui_pocket.GpuiActivity"
CRASH = re.compile(r"FATAL EXCEPTION|Fatal signal|panicked|ANR in " + ID)
SCROLLS = 25


def adb(*args):
    return subprocess.run(
        ["adb", *args], stdin=subprocess.DEVNULL, capture_output=True, timeout=120
    ).stdout.decode("utf-8", "replace")


def number(output):
    return int(re.findall(r"\d+", output)[-1])


DENSITY = number(adb("shell", "wm", "density"))
WIDTH, HEIGHT = map(int, re.findall(r"(\d+)x(\d+)", adb("shell", "wm", "size"))[-1])
# Bounds are whole pixels: allow the rounding of one.
TARGET = 48 * DENSITY / 160 - 1


class Node:
    def __init__(self, element):
        a = element.attrib
        self.cls = a["class"].rsplit(".", 1)[-1]
        self.name = a.get("content-desc") or a.get("text") or a.get("hint") or ""
        self.text = a.get("text", "")
        self.x0, self.y0, self.x1, self.y1 = map(int, re.findall(r"-?\d+", a["bounds"]))
        for flag in ("clickable", "checkable", "checked", "selected", "enabled",
                     "focusable", "scrollable", "password"):
            setattr(self, flag, a.get(flag) == "true")
        # A control without a name, holding named text, takes that name.
        if not self.name:
            self.name = " ".join(
                e.attrib.get("content-desc") or e.attrib.get("text") or ""
                for e in element.iter() if e is not element
            ).strip()

    @property
    def control(self):
        if self.cls in ("Button", "CheckBox", "RadioButton", "ToggleButton",
                        "EditText", "SeekBar", "Spinner", "MenuItem"):
            return True
        # What else takes the focus is a control, but the page itself and
        # what only scrolls.
        page = self.x1 - self.x0 == WIDTH and self.y1 - self.y0 == HEIGHT
        return self.focusable and not page and self.cls not in ("ListView", "GridView")

    def line(self):
        flags = "".join(k for k, v in (("c", self.clickable), ("k", self.checkable),
                        ("+", self.checked), ("s", self.selected),
                        ("d", not self.enabled), ("f", self.focusable),
                        ("S", self.scrollable)) if v)
        value = f" text={self.text!r}" if self.text and self.text != self.name else ""
        return (f"{self.cls:12} {flags:5} [{self.x0},{self.y0}]"
                f" {self.x1 - self.x0}x{self.y1 - self.y0} {self.name!r}{value}")


def dump():
    """The nodes of the gallery. GPUI builds its tree once a reader is there, so
    the first read after a launch can be empty."""
    for _ in range(6):
        out = adb("exec-out", "uiautomator", "dump", "/dev/tty")
        end = out.find("</hierarchy>")
        if end >= 0:
            try:
                root = ET.fromstring(out[out.find("<hierarchy"):end + 12])
            except ET.ParseError:
                root = None
            if root is not None:
                nodes = [Node(e) for e in root.iter("node") if e.attrib.get("package") == ID]
                if any(n.name for n in nodes):
                    return nodes
        time.sleep(1)
    return []


def open_page(slug):
    adb("shell", "am", "start", "-W", "-S", "-a", "android.intent.action.VIEW",
        "-d", "pocketui://" + slug, ACTIVITY)
    for _ in range(10):
        nodes = dump()
        if nodes:
            return nodes
        time.sleep(1)
    return []


def top_of(nodes):
    """The bottom edge of the app bar, under which the page scrolls."""
    for n in nodes:
        if n.cls == "Button" and n.name == "Back":
            return n.y1 + 8 * DENSITY // 160
    return HEIGHT // 8


def swipe(up=True, x=12):
    a, b = (HEIGHT * 7 // 10, HEIGHT * 4 // 10)
    if not up:
        a, b = b, a
    # Slow, so that it does not fling; in the margin, where no Component is.
    adb("shell", "input", "swipe", str(x), str(a), str(x), str(b), "600")
    time.sleep(0.5)


def read_page(nodes):
    """Every control of the page, at its largest size seen while scrolling."""
    seen, before = {}, None
    for _ in range(SCROLLS):
        shape = [(n.cls, n.name, n.y0) for n in nodes]
        if shape == before:
            break
        before = shape
        for n in nodes:
            key = (n.cls, n.name)
            old = seen.get(key)
            if old is None or (n.x1 - n.x0) * (n.y1 - n.y0) > (old.x1 - old.x0) * (old.y1 - old.y0):
                seen[key] = n
        swipe()
        nodes = dump()
    return list(seen.values())


failed = False


def report(kind, page, what):
    global failed
    failed |= kind == "fail"
    print(f"{kind:5} {page}: {what}", flush=True)


def find(page, name, cls=None, want=True):
    """The first node with this name (a regular expression), scrolled into the page."""
    nodes = dump()
    for direction in [True] * 8 + [False] * 16:
        top = top_of(nodes)
        # A control first: a page can carry the name of its own dot.
        for n in sorted(nodes, key=lambda n: not n.focusable):
            if re.fullmatch(name, n.name, re.S) and cls in (None, n.cls):
                if n.y0 >= top - 16 and n.y1 <= HEIGHT * 0.975 and n.y1 > n.y0:
                    return n
        swipe(direction)
        nodes = dump()
    if want:
        report("fail", page, f"no node {name!r}")
    return None


def tap(node):
    adb("shell", "input", "tap", str((node.x0 + node.x1) // 2), str((node.y0 + node.y1) // 2))
    time.sleep(1)


def toggles(page, name, cls=None, attribute="checked"):
    """Taps the control and expects the attribute to flip."""
    node = find(page, name, cls)
    if node is None:
        return
    was = getattr(node, attribute)
    tap(node)
    now = find(page, name, cls)
    if now is not None:
        ok = getattr(now, attribute) != was
        report("pass" if ok else "fail", page,
               f"{name!r} {attribute} {was} -> {getattr(now, attribute)}")


def present(name, cls=None):
    return any(re.fullmatch(name, n.name, re.S) and cls in (None, n.cls) for n in dump())


def appears(page, what, name, cls=None):
    for _ in range(3):
        if present(name, cls):
            report("pass", page, f"{what} shows {name!r}")
            return True
        time.sleep(1)
    report("fail", page, f"{what} does not show {name!r}")
    return False


def vanishes(page, what, name, cls=None):
    for _ in range(3):
        if not present(name, cls):
            report("pass", page, f"{what} removes {name!r}")
            return
        time.sleep(1)
    report("fail", page, f"{what} leaves {name!r}")


def back():
    adb("shell", "input", "keyevent", "BACK")
    time.sleep(1)


def shows(control, name, cls=None):
    def run(page):
        node = find(page, control)
        if node is not None:
            tap(node)
            appears(page, repr(control), name, cls)
    return run


def removes(control, name, cls=None):
    def run(page):
        node = find(page, control)
        if node is not None:
            tap(node)
            vanishes(page, repr(control), name, cls)
    return run


def overlay(control, name, cls=None, backs=1):
    """Opens an overlay and closes it with Back; the page must stay."""
    def run(page):
        node = find(page, control)
        if node is None:
            return
        tap(node)
        if appears(page, repr(control), name, cls):
            for _ in range(backs):
                back()
            vanishes(page, "Back", name, cls)
            appears(page, "Back", re.escape(control))
    return run


def checks(name, attribute="checked"):
    return lambda page: toggles(page, name, attribute=attribute)


def snackbar(page):
    node = find(page, "With an action")
    if node is None:
        return
    tap(node)
    if appears(page, "'With an action'", "Message deleted"):
        for n in dump():
            if n.name == "Dismiss":
                tap(n)
                vanishes(page, "'Dismiss'", "Message deleted")
                return
        report("fail", page, "no node 'Dismiss'")


def steps_up(page):
    node = find(page, "Guests", "NumberPicker")
    button = find(page, "One guest more")
    if node is None or button is None:
        return
    tap(button)
    now = find(page, "Guests", "NumberPicker")
    if now is not None:
        report("pass" if now.text != node.text else "fail", page,
               f"Guests {node.text!r} -> {now.text!r}")


def chooses(page):
    """A select says what was chosen."""
    node = find(page, "Size", "Spinner")
    if node is None:
        return
    tap(node)
    item = find(page, "Medium", "MenuItem")
    if item is not None:
        tap(item)
        now = find(page, "Size", "Spinner")
        if now is not None:
            report("pass" if now.text == "Medium" else "fail", page,
                   f"choosing Medium, the value reads {now.text!r}")


# The tabs of each page, badge included.
TABS = {
    "navigation": ("Home", "Find, 3", "First", "Second, 3", "Overview", "Details of the trip",
                   "Documents", "Participants"),
    "content": ("Plan a trip", "Share it", "Keep it offline"),
}

# What each page does when tapped.
ACTIONS = {
    "buttons": [checks("Favourite, Filled")],
    "chips": [checks("Nearby"), checks("Sun"), checks("Week"), removes("Remove Ada", "Ada")],
    "selection": [checks("I agree"), checks("Second"), checks("Sync")],
    "form": [checks("Dark mode"), checks("Business"), checks("Design")],
    "menus": [
        overlay("Edit", "Copy.*", "MenuItem"),
        # The first Back closes the keyboard.
        overlay("Search the mail", "Invoices", backs=2),
    ],
    "navigation": [checks("Second, 3", "selected"), checks("Find, 3", "selected")],
    "lists": [shows("Documents, collapsed", "Documents, expanded")],
    "dialogs": [
        overlay("Open dialog", "Discard draft\\?", "Dialog"),
        overlay("Choose an account", "Work"),
        overlay("New event", "Save"),
        overlay("Share", "Copy the link"),
        overlay("Places", "Show all places"),
    ],
    "drawer": [overlay("Open drawer", "Mail", "Dialog")],
    "feedback": [snackbar],
    "rows": [shows("Actions for message 1", "Archive")],
    "content": [checks("Share it", "selected")],
    "select": [overlay("Size", "Medium", "MenuItem"), chooses],
    "number-stepper": [steps_up],
    "date": [checks("Friday 6 March 2026", "selected")],
    "time": [checks("AM")],
    "rating": [checks("4 of 5 stars")],
    "steps": [checks("Summary", "selected")],
    "button-groups": [overlay("More ways to send", "Send later", "MenuItem")],
    "fab-menu": [overlay("Add", "Photo", "MenuItem")],
}


def check(slug):
    adb("logcat", "-c")
    nodes = open_page(slug)
    if not nodes:
        report("fail", slug, "no accessibility tree")
    else:
        seen = read_page(nodes)
        if os.environ.get("TREE"):
            for n in sorted(seen, key=lambda n: n.control, reverse=True):
                print("      ", n.line())
        controls = [n for n in seen if n.control]
        bad = 0
        for n in controls:
            if not n.name:
                report("fail", slug, f"control without a name: {n.line()}")
                bad += 1
            # A link inside a line of text cannot be 48 dp (WCAG 2.5.8, inline).
            link = n.name.endswith(", link")
            # Tabs say their role by a description, which uiautomator does not show, and a
            # group that scrolls is a ViewGroup.
            tab = n.cls == "View" and n.name in TABS.get(slug, ())
            pages = n.cls == "ViewGroup" and n.scrollable
            if n.cls in ("View", "ViewGroup") and not (link or tab or pages):
                report("fail", slug, f"control without a role: {n.line()}")
                bad += 1
            if not link and (n.x1 - n.x0 < TARGET or n.y1 - n.y0 < TARGET):
                report("fail", slug, f"target under 48 dp: {n.line()}")
                bad += 1
        if not bad:
            report("pass", slug, f"{len(controls)} controls named, with a role, 48 dp")
        for action in ACTIONS.get(slug, []):
            open_page(slug)
            action(slug)
    log = adb("logcat", "-d")
    crash = [line for line in log.splitlines() if CRASH.search(line)]
    if crash or not adb("shell", "pidof", ID).strip():
        report("fail", slug, "crash: " + (crash[0][:200] if crash else "the process is gone"))


router = open(os.environ["GALLERY_ROUTER"], encoding="utf-8").read()
PAGES = [s for s in re.findall(r'Screen::\w+ => "([a-z-]+)",', router) if s != "index"]
for page in sys.argv[1:] or PAGES:
    check(page)
sys.exit(1 if failed else 0)
PY
