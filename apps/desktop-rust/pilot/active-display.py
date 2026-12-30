"""Keep the display active only while a Windows pilot measurement runs."""
import ctypes
import statistics
import subprocess
import sys
import time

CONTINUOUS = 0x80000000
DISPLAY_REQUIRED = 2
SYSTEM_REQUIRED = 1


def refresh():
    samples = []
    for _ in range(12):
        start = time.perf_counter()
        if ctypes.windll.dwmapi.DwmFlush() < 0:
            raise RuntimeError("DwmFlush failed")
        samples.append((time.perf_counter() - start) * 1000)
    value = statistics.median(samples)
    print(f"Independent display wait median {value:.3f} ms", flush=True)
    return value


def run(command):
    state = ctypes.windll.kernel32.SetThreadExecutionState
    state.restype = ctypes.c_uint
    previous = state(CONTINUOUS | DISPLAY_REQUIRED | SYSTEM_REQUIRED)
    if not previous:
        raise ctypes.WinError()
    try:
        if refresh() > 50:
            user = ctypes.windll.user32
            user.GetDesktopWindow.restype = ctypes.c_void_p
            # WM_SYSCOMMAND / SC_MONITORPOWER / power on. No synthetic input.
            user.DefWindowProcW(ctypes.c_void_p(user.GetDesktopWindow()), 0x112,
                                0xF170, ctypes.c_ssize_t(-1))
            time.sleep(5)
            if refresh() > 50:
                raise RuntimeError("Display unavailable for timing")
        result = subprocess.run(command, check=False)
        if refresh() > 50:
            raise RuntimeError("Display unavailable at end of trial")
        return result.returncode
    finally:
        if not state(previous):
            raise ctypes.WinError()


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("Supply a pilot command")
    sys.exit(run(sys.argv[1:]))
