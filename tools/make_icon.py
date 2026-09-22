"""生成应用图标：多尺寸 .ico（供 Windows exe 嵌入）+ png（预览）。

用法：

    python tools/make_icon.py                    # 默认写 ./assets/
    python tools/make_icon.py --assets path/dir

形状画在 4 倍尺寸上再降采样，所以边缘自带抗锯齿，不必手工描边。
改图标 = 改下面那几组常量再跑一次。

ngy-toy-tools 主题：深蓝渐变底 + 金色齿轮（开发工具箱）。
"""

from __future__ import annotations

import argparse
import math
from pathlib import Path

from PIL import Image, ImageDraw

BASE = 256  # 最终基准边长
SUPERSAMPLE = 4
CANVAS = BASE * SUPERSAMPLE  # 绘制用画布

# 底色比 Windows 深色任务栏（约 #1F1F1F）亮一档。用纯黑会和任务栏糊在一起，轮廓就没了。
BG_TOP = (56, 68, 92)
BG_BOTTOM = (30, 40, 58)
# 齿轮用暖金色，在深底上辨识度最高。
GEAR_TOP = (255, 214, 102)
GEAR_BOTTOM = (243, 158, 44)

CORNER_RATIO = 0.22
GEAR_HEIGHT_RATIO = 0.68  # 齿轮外径占画布比例。16px 下再小就认不出是齿轮了。
GEAR_TEETH = 8            # 齿数。16px 下 8 齿仍可辨，再多就糊成一团。
TOOTH_FRACTION = 0.45     # 齿顶占一个齿距的角度比例
HOLE_RATIO = 0.30         # 中心孔半径 / 齿根半径

ICO_SIZES = [(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)]


def vertical_gradient(
    size: int, top: tuple[int, int, int], bottom: tuple[int, int, int]
) -> Image.Image:
    """竖直渐变。逐行生成再放大，比逐像素赋值快三个数量级。"""
    column = Image.new("RGB", (1, size))
    pixels = column.load()
    for y in range(size):
        t = y / max(size - 1, 1)
        pixels[0, y] = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
    return column.resize((size, size), Image.Resampling.NEAREST)


def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, size - 1, size - 1), radius=radius, fill=255
    )
    return mask


def gear_mask(canvas: int, height_ratio: float) -> Image.Image:
    """居中齿轮（带中心孔）的遮罩。

    齿轮旋转对称，重心就在圆心上，不用像五角星那样按包围盒再平移。
    """
    outer = canvas * height_ratio / 2
    root = outer / 1.28  # 齿高约为外径的 22%，小尺寸下仍看得出齿
    hole = root * HOLE_RATIO
    center = canvas / 2

    pitch = 2 * math.pi / GEAR_TEETH
    tooth_half = pitch * TOOTH_FRACTION / 2

    points: list[tuple[float, float]] = []
    for index in range(GEAR_TEETH):
        angle = -math.pi / 2 + index * pitch
        for radius, offset in (
            (root, -pitch / 2),
            (outer, -tooth_half),
            (outer, tooth_half),
            (root, pitch / 2),
        ):
            a = angle + offset
            points.append((center + radius * math.cos(a), center + radius * math.sin(a)))

    mask = Image.new("L", (canvas, canvas), 0)
    draw = ImageDraw.Draw(mask)
    draw.polygon(points, fill=255)
    draw.ellipse(
        (center - hole, center - hole, center + hole, center + hole), fill=0
    )
    return mask


def render(canvas: int) -> Image.Image:
    icon = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    icon.paste(
        vertical_gradient(canvas, BG_TOP, BG_BOTTOM),
        (0, 0),
        rounded_mask(canvas, round(canvas * CORNER_RATIO)),
    )

    icon.paste(vertical_gradient(canvas, GEAR_TOP, GEAR_BOTTOM), (0, 0), gear_mask(canvas, GEAR_HEIGHT_RATIO))
    return icon


def build(assets: Path) -> tuple[Path, Path]:
    assets.mkdir(parents=True, exist_ok=True)
    base = render(CANVAS).resize((BASE, BASE), Image.Resampling.LANCZOS)

    png = assets / "icon.png"
    ico = assets / "icon.ico"
    base.save(png)
    # Pillow 会为每个尺寸单独重采样，不要自己先缩好再塞进去。
    base.save(ico, format="ICO", sizes=ICO_SIZES)
    return ico, png


def main() -> None:
    parser = argparse.ArgumentParser(description="生成应用图标")
    parser.add_argument(
        "--assets",
        type=Path,
        default=Path("assets"),
        help="输出目录（默认 ./assets）",
    )
    args = parser.parse_args()

    ico, png = build(args.assets)
    print(f"已写入 {ico}（{len(ICO_SIZES)} 个尺寸）与 {png}")
    print("定稿前跑 scripts/preview_sizes.py 看一眼小尺寸效果。")


if __name__ == "__main__":
    main()
