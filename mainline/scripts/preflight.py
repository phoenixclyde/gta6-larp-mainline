# -*- coding: utf-8 -*-
"""Pre-flight self check before launching the game (read-only).
Checks: display layout vs LARP_WINDOW_AT / settings.resolution, leftover processes,
recent watchdog dumps, uptime.

Usage: python preflight.py [deploy_dir]
"""
import ctypes
import ctypes.wintypes as wt
import glob
import os
import re
import struct
import subprocess
import sys
import time

# No machine-specific default path in the public repo (D-007): pass the deploy dir
# as argv[1] or set LARP_DEPLOY.
DEPLOY = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("LARP_DEPLOY", "")
if not DEPLOY:
    raise SystemExit("usage: python preflight.py <deploy_dir>  (or set LARP_DEPLOY)")

U = ctypes.windll.user32
K = ctypes.windll.kernel32


class DEVMODE(ctypes.Structure):
    _fields_ = [
        ("dmDeviceName", wt.WCHAR * 32), ("dmSpecVersion", wt.WORD), ("dmDriverVersion", wt.WORD),
        ("dmSize", wt.WORD), ("dmDriverExtra", wt.WORD), ("dmFields", wt.DWORD),
        ("dmPositionX", ctypes.c_long), ("dmPositionY", ctypes.c_long),
        ("dmDisplayOrientation", wt.DWORD), ("dmDisplayFixedOutput", wt.DWORD),
        ("dmColor", wt.SHORT), ("dmDuplex", wt.SHORT), ("dmYResolution", wt.SHORT),
        ("dmTTOption", wt.SHORT), ("dmCollate", wt.SHORT), ("dmFormName", wt.WCHAR * 32),
        ("dmLogPixels", wt.WORD), ("dmBitsPerPel", wt.DWORD), ("dmPelsWidth", wt.DWORD),
        ("dmPelsHeight", wt.DWORD), ("dmDisplayFlags", wt.DWORD), ("dmDisplayFrequency", wt.DWORD),
        ("dmICMMethod", wt.DWORD), ("dmICMIntent", wt.DWORD), ("dmMediaType", wt.DWORD),
        ("dmDitherType", wt.DWORD), ("dmReserved1", wt.DWORD), ("dmReserved2", wt.DWORD),
        ("dmPanningWidth", wt.DWORD), ("dmPanningHeight", wt.DWORD),
    ]


U.EnumDisplaySettingsW.argtypes = [wt.LPCWSTR, wt.DWORD, ctypes.POINTER(DEVMODE)]
U.EnumDisplaySettingsW.restype = wt.BOOL

disp = []
for i in range(1, 9):
    dev = "\\\\.\\DISPLAY%d" % i
    dm = DEVMODE()
    dm.dmSize = ctypes.sizeof(DEVMODE)
    if not U.EnumDisplaySettingsW(dev, 0xFFFFFFFF, ctypes.byref(dm)):
        break
    disp.append((dev, dm.dmPositionX, dm.dmPositionY, dm.dmPelsWidth, dm.dmPelsHeight, dm.dmDisplayFrequency))

print("== displays ==")
for d in disp:
    print("  %s: %dx%d@%dHz at (%d,%d) -> x %d..%d, y %d..%d" % (
        d[0], d[3], d[4], d[5], d[1], d[2], d[1], d[1] + d[3], d[2], d[2] + d[4]))

u_path = os.path.join(DEPLOY, "user.ps1")
win = None
if os.path.exists(u_path):
    u = open(u_path, encoding="utf-8", errors="replace").read()
    m = re.search(r"LARP_WINDOW_AT\s*=\s*'([^']+)'", u)
    if m:
        win = [int(x) for x in m.group(1).split(",")]
s_path = os.path.join(DEPLOY, r"data\7952987A\settings.ini")
res = "default"
if os.path.exists(s_path):
    s = open(s_path, encoding="utf-8", errors="replace").read()
    mr = re.search(r"^\s*resolution\s*=\s*(\S+)", s, re.M)
    if mr:
        res = mr.group(1)
print("== config ==")
print("  LARP_WINDOW_AT=%s  settings.resolution=%s" % (win, res))

problems = []
if win:
    wx, wy = win[0], win[1]
    ww = win[2] if len(win) > 2 else None
    wh = win[3] if len(win) > 3 else None
    hits = [d for d in disp if d[1] <= wx < d[1] + d[3] and d[2] <= wy < d[2] + d[4]]
    if not hits:
        problems.append("window origin (%d,%d) is NOT inside any display" % (wx, wy))
    else:
        d = hits[0]
        print("  window origin lands on %s (%dx%d@%d); display at (%d,%d)" % (d[0], d[3], d[4], d[5], d[1], d[2]))
        if ww and wh and (ww != d[3] or wh != d[4]):
            problems.append("window size %dx%d != display %dx%d (mismatch => scaling / over- or under-render)" % (ww, wh, d[3], d[4]))
        if res not in ("default", "%dx%d" % (ww, wh)):
            problems.append("settings.resolution=%s != window size %sx%s" % (res, ww, wh))
elif os.path.exists(u_path):
    problems.append("user.ps1 has no LARP_WINDOW_AT")

print("== processes ==")
for name in ("larp.exe", "wallpaper64.exe", "wallpaper32.exe"):
    out = subprocess.run(["tasklist", "/FI", "IMAGENAME eq " + name, "/NH"], capture_output=True, text=True, encoding="gbk", errors="replace")
    for l in (out.stdout or "").splitlines():
        if name.split(".")[0] in l.lower() and l.strip():
            print("  RUNNING:", l.strip())
            if name.startswith("wallpaper") or name == "larp.exe":
                problems.append("process running: %s" % name)

print("== watchdog dumps (last 5) ==")
ds = sorted(glob.glob(r"C:\Windows\LiveKernelReports\WATCHDOG\*.dmp"), key=os.path.getmtime, reverse=True)[:5]
for f in ds:
    b = open(f, "rb").read(0x60)
    code = struct.unpack_from("<I", b, 0x38)[0]
    print("  %s  code=0x%x  mtime=%s" % (os.path.basename(f), code, time.strftime("%m-%d %H:%M", time.localtime(os.path.getmtime(f)))))

print("== uptime ==")
ms = K.GetTickCount64()
print("  up %.1f min" % (ms / 60000.0))

print("== verdict ==")
if problems:
    for p in problems:
        print("  PROBLEM:", p)
else:
    print("  OK")
