"""皮肤验证：偏好 × 平台外观 → 色板、切换持久化、以及（有交互桌面时的）画面亮度。

用法（先 `cargo build`）：

    python scripts/verify_skin.py

四步：

  1. `skin=dark`     → 自检日志应报 skin=dark
  2. `skin=light`    → 自检日志应报 skin=light
  3. 无配置文件      → 自检日志应与系统主题一致（读注册表 AppsUseLightTheme）
  4. 点击切换控件里的另一项 → 日志打出 switched 且配置文件写入新偏好

**为什么是自检日志而不是抓像素**：本机这个会话里 `GetForegroundWindow() == 0`
（没有交互桌面），屏幕 DC 被拒（`err 5`），`PrintWindow` 返回 0、内容全零 ——
抓不到任何像素。所以脚本把像素抓取降级成「有桌面时才做」的补充检查，
主线换成程序自己打出的 `skin-trace` 行：它证明磁盘偏好 → 全局状态 → 色板选择这条链
在真实二进制里走通了；配合 `theme` 模块里针对两套色板的亮度断言（canvas 一暗一明、
surface 都浮在 canvas 之上），能覆盖「皮肤是否生效」里可自动化的部分。
**剩下验不了的是「Windows 实际怎么画它」**，那需要肉眼确认。

坐标怎么来的：点击位置由本仓库布局常量（品牌行 `px(40)`/`py(20)`、切换控件分段
`px(10)`、字号 12）推算再乘 DPI 缩放，不依赖截图 —— 反正也截不到。
"""

from __future__ import annotations

import ctypes
import os
import shutil
import subprocess
import sys
import time
import winreg
from ctypes import wintypes as w
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
EXE = ROOT / "target" / "debug" / "ngy-toy-tools.exe"
CONFIG = Path(os.environ["APPDATA"]) / "ngy-toy-tools" / "config"
BACKUP = CONFIG.with_suffix(".bak-verify")
OUT = ROOT / ".workbuddy" / "verify"

user32 = ctypes.WinDLL("user32", use_last_error=True)
gdi32 = ctypes.WinDLL("gdi32", use_last_error=True)
user32.SetProcessDPIAware()

WM_LBUTTONDOWN = 0x0201
WM_LBUTTONUP = 0x0202
PW_RENDERFULLCONTENT = 2

# 品牌行布局常量（与 src/home.rs 保持一致）
BRAND_PAD_X = 40.0
BRAND_PAD_Y = 20.0
BRAND_ICON = 40.0
PICKER_PAD = 2.0
PICKER_GAP = 2.0
SEG_PAD_X = 10.0
FONT_H = 12.0  # 切换控件字号，中文按 1 字 ≈ 1 字号估算

OPTIONS = [("跟随系统", 4), ("深色", 2), ("浅色", 2)]

failures: list[str] = []


def system_is_light() -> bool:
    key = winreg.OpenKey(
        winreg.HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
    )
    try:
        value, _ = winreg.QueryValueEx(key, "AppsUseLightTheme")
        return bool(value)
    finally:
        winreg.CloseKey(key)


def write_config(text: str | None) -> None:
    if text is None:
        CONFIG.unlink(missing_ok=True)
        return
    CONFIG.parent.mkdir(parents=True, exist_ok=True)
    CONFIG.write_text(text, encoding="utf-8")


def read_config() -> str:
    return CONFIG.read_text(encoding="utf-8") if CONFIG.exists() else ""


# ------------------------------------------------------------------ 进程 / 窗口


def start_app(tag: str) -> subprocess.Popen:
    OUT.mkdir(parents=True, exist_ok=True)
    log = open(OUT / f"{tag}.log", "wb")
    env = dict(os.environ, NGY_SKIN_TRACE="1")
    return subprocess.Popen([str(EXE)], stdout=log, stderr=subprocess.STDOUT, env=env)


def find_main_window(pid: int, timeout: float = 40.0) -> int:
    """轮询等窗口出现（debug 构建起窗口要几秒），别只 sleep。"""
    found: list[int] = []

    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def enum_proc(hwnd, _lparam):
        owner = w.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(hwnd):
            if user32.GetWindowTextLengthW(hwnd) > 0:
                found.append(hwnd)
        return True

    deadline = time.time() + timeout
    while time.time() < deadline:
        found.clear()
        user32.EnumWindows(enum_proc, 0)
        if found:
            return found[0]
        time.sleep(0.5)
    return 0


def stop_app(proc: subprocess.Popen) -> None:
    if proc.poll() is None:
        proc.kill()
        proc.wait(timeout=10)
    time.sleep(0.5)


def trace_lines(tag: str) -> list[str]:
    path = OUT / f"{tag}.log"
    if not path.exists():
        return []
    text = path.read_text(encoding="utf-8", errors="replace")
    return [line for line in text.splitlines() if "skin-trace" in line]


# ------------------------------------------------------------------ 点击


def client_geometry(hwnd: int) -> tuple[int, int, int, int, float]:
    """返回 (客户区宽, 客户区高, 客户区相对截图的原点 x/y, DPI 缩放)。"""
    rect = w.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    origin = w.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(origin))
    client = w.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(client))
    dpi = user32.GetDpiForWindow(hwnd) if hasattr(user32, "GetDpiForWindow") else 96
    scale = (dpi or 96) / 96.0
    return client.right, client.bottom, origin.x - rect.left, origin.y - rect.top, scale


def segment_centers(client_w: int, scale: float) -> list[tuple[str, int, int]]:
    """按布局常量推算三个分段在客户区里的中心（物理像素）。"""
    widths = [SEG_PAD_X * 2 + glyphs * FONT_H for _, glyphs in OPTIONS]
    total = PICKER_PAD * 2 + sum(widths) + PICKER_GAP * 2
    left = client_w - BRAND_PAD_X * scale - total * scale
    top = (BRAND_PAD_Y + BRAND_ICON / 2) * scale
    centers = []
    cursor = left + PICKER_PAD * scale
    for (label, _), width in zip(OPTIONS, widths):
        centers.append((label, int(cursor + width * scale / 2), int(top)))
        cursor += (width + PICKER_GAP) * scale
    return centers


def click_client(hwnd: int, x: int, y: int) -> None:
    lparam = (y << 16) | (x & 0xFFFF)
    user32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lparam)
    time.sleep(0.08)
    user32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lparam)
    time.sleep(0.6)


# ------------------------------------------------------------------ 抓像素（尽力而为）


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", w.DWORD), ("biWidth", w.LONG), ("biHeight", w.LONG), ("biPlanes", w.WORD),
        ("biBitCount", w.WORD), ("biCompression", w.DWORD), ("biSizeImage", w.DWORD),
        ("biXPelsPerMeter", w.LONG), ("biYPelsPerMeter", w.LONG), ("biClrUsed", w.DWORD),
        ("biClrImportant", w.DWORD),
    ]


class BITMAPINFO(ctypes.Structure):
    _fields_ = [("bmiHeader", BITMAPINFOHEADER), ("bmiColors", w.DWORD * 3)]


def try_capture(hwnd: int) -> Image.Image | None:
    """抓窗口表面。返回 None 表示当前会话抓不到（锁屏 / 无交互桌面 / 权限受限）。"""
    rect = w.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    width, height = rect.right - rect.left, rect.bottom - rect.top
    if width <= 0 or height <= 0:
        return None

    window_dc = user32.GetWindowDC(hwnd)
    mem_dc = gdi32.CreateCompatibleDC(window_dc)
    bitmap = gdi32.CreateCompatibleBitmap(window_dc, width, height)
    gdi32.SelectObject(mem_dc, bitmap)
    ok = user32.PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT)

    header = BITMAPINFOHEADER()
    header.biSize = ctypes.sizeof(BITMAPINFOHEADER)
    header.biWidth = width
    header.biHeight = -height
    header.biPlanes = 1
    header.biBitCount = 32
    info = BITMAPINFO()
    info.bmiHeader = header
    buffer = ctypes.create_string_buffer(width * height * 4)
    gdi32.GetDIBits(mem_dc, bitmap, 0, height, buffer, ctypes.byref(info), 0)

    gdi32.DeleteObject(bitmap)
    gdi32.DeleteDC(mem_dc)
    user32.ReleaseDC(hwnd, window_dc)

    if not ok:
        return None
    # GetDIBits 给的是 BGRA。
    image = Image.frombytes("RGBA", (width, height), buffer.raw, "raw", "BGRA").convert("L")
    extrema = image.getextrema()
    if extrema[0] == extrema[1]:
        return None  # 纯色 = 没抓到内容
    return image


# ------------------------------------------------------------------ 用例


def launch(tag: str) -> tuple[subprocess.Popen, int]:
    proc = start_app(tag)
    hwnd = find_main_window(proc.pid)
    if not hwnd:
        log = (OUT / f"{tag}.log").read_text(encoding="utf-8", errors="replace")[-1500:]
        stop_app(proc)
        raise RuntimeError(f"{tag}：窗口没出现。程序输出：\n{log}")
    time.sleep(1.5)
    return proc, hwnd


def check_startup(tag: str, config: str | None, expected: str) -> None:
    write_config(config)
    proc, hwnd = launch(tag)
    try:
        lines = trace_lines(tag)
        print(f"{tag:<10} 期望 skin={expected}")
        for line in lines:
            print(f"           {line}")
        if not lines:
            failures.append(f"{tag}：没有打出 skin-trace（NGY_SKIN_TRACE 没生效？）")
            return
        if f"skin={expected}" not in lines[0]:
            failures.append(f"{tag}：期望 skin={expected}，实际：{lines[0]}")
        image = try_capture(hwnd)
        if image is None:
            print("           抓像素：本会话不可用（无交互桌面 / 权限受限），跳过亮度检查")
        else:
            mean = sum(image.getdata()) / (image.width * image.height)
            print(f"           画面平均亮度 {mean:.1f}")
            bright = mean > 128
            if bright != (expected == "light"):
                failures.append(f"{tag}：期望{'亮' if expected == 'light' else '暗'}画面，实测亮度 {mean:.1f}")
            image.save(OUT / f"{tag}.png")
    finally:
        stop_app(proc)


def check_switch() -> None:
    """点切换控件里「与当前相反」的那一项，验证画面走通 + 配置落盘。"""
    write_config(None)
    os_light = system_is_light()
    # 当前皮肤由系统决定，点对面那一项才不是空操作（相同偏好会被去重直接返回）。
    target = "深色" if os_light else "浅色"
    expect_key = "skin=dark" if os_light else "skin=light"

    proc, hwnd = launch("switch")
    try:
        client_w, _, _, _, scale = client_geometry(hwnd)
        centers = segment_centers(client_w, scale)
        print(f"{'switch':<10} 系统主题={'浅色' if os_light else '深色'}，点击「{target}」")
        print(f"           分段中心（客户区物理像素）：{centers}")
        picked = [c for c in centers if c[0] == target][0]
        click_client(hwnd, picked[1], picked[2])
        time.sleep(1.2)

        lines = trace_lines("switch")
        print("           切换后日志：")
        for line in lines:
            print(f"           {line}")
        text = read_config()
        print(f"           配置：{text.strip().splitlines()[-1] if text.strip() else '(空)'}")

        if not any("switched" in line for line in lines):
            failures.append(f"点击「{target}」没有触发皮肤切换（坐标推算可能不准，或控件没响应）")
        elif f"skin={'dark' if os_light else 'light'}" not in lines[-1]:
            failures.append(f"切换后的皮肤不对：{lines[-1]}")
        if expect_key not in text:
            failures.append(f"切换后配置应含 {expect_key}，实际：{text!r}")
    finally:
        stop_app(proc)


def main() -> None:
    if not EXE.is_file():
        print(f"找不到 {EXE}，先跑 cargo build", file=sys.stderr)
        raise SystemExit(1)

    OUT.mkdir(parents=True, exist_ok=True)
    proc = subprocess.Popen([str(EXE)], stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
    time.sleep(2)
    hwnd = find_main_window(proc.pid, timeout=30)
    capture_ok = hwnd and try_capture(hwnd) is not None
    stop_app(proc)
    write_config(None)
    if capture_ok:
        print("本会话可以抓像素：亮度检查参与判定\n")
    else:
        print(
            "本会话抓不到窗口像素（无交互桌面 / 屏幕 DC 被拒），"
            "亮度检查跳过；下面靠程序自检日志判定\n"
        )

    # 跑之前把用户真实配置挪走，结束时无条件还回去。
    if CONFIG.exists():
        shutil.copy2(CONFIG, BACKUP)
    try:
        check_startup("dark", "skin=dark\n", "dark")
        check_startup("light", "skin=light\n", "light")
        check_startup("system", None, "light" if system_is_light() else "dark")
        check_switch()
    finally:
        if BACKUP.exists():
            shutil.move(str(BACKUP), str(CONFIG))
        else:
            write_config(None)

    print()
    if failures:
        print("未通过：")
        for item in failures:
            print(f"  - {item}")
        raise SystemExit(1)
    print("全部通过。日志见 .workbuddy/verify/")


if __name__ == "__main__":
    main()
