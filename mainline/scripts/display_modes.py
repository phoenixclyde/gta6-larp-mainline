import ctypes, ctypes.wintypes as wt
u = ctypes.windll.user32
class DEVMODE(ctypes.Structure):
    _fields_ = [("dmDeviceName", wt.WCHAR*32), ("dmSpecVersion", wt.WORD), ("dmDriverVersion", wt.WORD),
                ("dmSize", wt.WORD), ("dmDriverExtra", wt.WORD), ("dmFields", wt.DWORD),
                ("dmPositionX", ctypes.c_long), ("dmPositionY", ctypes.c_long), ("dmDisplayOrientation", wt.DWORD), ("dmDisplayFixedOutput", wt.DWORD),
                ("dmColor", wt.SHORT), ("dmDuplex", wt.SHORT), ("dmYResolution", wt.SHORT), ("dmTTOption", wt.SHORT), ("dmCollate", wt.SHORT),
                ("dmFormName", wt.WCHAR*32), ("dmLogPixels", wt.WORD), ("dmBitsPerPel", wt.DWORD), ("dmPelsWidth", wt.DWORD), ("dmPelsHeight", wt.DWORD),
                ("dmDisplayFlags", wt.DWORD), ("dmDisplayFrequency", wt.DWORD), ("dmICMMethod", wt.DWORD), ("dmICMIntent", wt.DWORD),
                ("dmMediaType", wt.DWORD), ("dmDitherType", wt.DWORD), ("dmReserved1", wt.DWORD), ("dmReserved2", wt.DWORD),
                ("dmPanningWidth", wt.DWORD), ("dmPanningHeight", wt.DWORD)]
u.EnumDisplaySettingsW.argtypes = [wt.LPCWSTR, wt.DWORD, ctypes.POINTER(DEVMODE)]
u.EnumDisplaySettingsW.restype = wt.BOOL
ENUM_CURRENT_SETTINGS = 0xFFFFFFFF
for i in range(20):
    dev = "\\\\.\\DISPLAY%d" % (i+1)
    dm = DEVMODE(); dm.dmSize = ctypes.sizeof(DEVMODE)
    ok = u.EnumDisplaySettingsW(dev, ENUM_CURRENT_SETTINGS, ctypes.byref(dm))
    if ok:
        print(f"{dev}: {dm.dmPelsWidth}x{dm.dmPelsHeight} @{dm.dmDisplayFrequency}Hz {dm.dmBitsPerPel}bpp pos=({dm.dmPositionX},{dm.dmPositionY}) orient={dm.dmDisplayOrientation}")
    else:
        break
