#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""يولّد كل أيقونات البرنامج من ملف SVG واحد (لوجو المؤسسة الرسمي).

الاستخدام:
    python3 tools/make_icons.py [path/to/app-icon.svg]

الافتراضي: desktop/src-tauri/icons/source/app-icon.svg

بيقرا من الـSVG حاجتين:
  1. الأيقونة الكاملة زي ما هي (البلاطة + اللوجو) → أيقونة ويندوز/لينكس
     وأيقونة أندرويد القديمة (ic_launcher).
  2. مجموعة <g id="logo"> لوحدها (من غير البلاطة) → طبقة foreground
     للأيقونة التكيفية في أندرويد، في المنطقة الآمنة (66%) من غير أي قص.
والخلفية (background) بيضاء صافية، لأن بلاطة اللوجو نفسها أبيض.

محتاج ImageMagick (`magick`، بيستخدم librsvg) + Pillow.
"""
import io
import os
import re
import subprocess
import sys
import tempfile

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ICON_DIR = os.path.join(ROOT, "desktop", "src-tauri", "icons")
RES = os.path.join(ROOT, "android", "app", "src", "main", "res")
DEFAULT_SVG = os.path.join(ICON_DIR, "source", "app-icon.svg")
# أيقونة المستمع (donor_listener.exe) — لوجو تاني، بيتغير لوحده
LISTENER_SVG = os.path.join(ROOT, "desktop", "sidecar", "listener-icon.svg")
LISTENER_ICO = os.path.join(ROOT, "desktop", "sidecar", "donor_listener.ico")

WIN_PNG = {"32x32.png": 32, "128x128.png": 128, "128x128@2x.png": 256, "icon.png": 512}
ICO_SIZES = [16, 24, 32, 48, 64, 128, 256]
ICNS_SIZES = [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128),
              (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024)]
# (الكثافة، مقاس الأيقونة القديمة، مقاس طبقة 108dp)
DENSITIES = [("mdpi", 48, 108), ("hdpi", 72, 162), ("xhdpi", 96, 216),
             ("xxhdpi", 144, 324), ("xxxhdpi", 192, 432)]
# نسبة اللوجو من كانفاس الأيقونة التكيفية — المنطقة الآمنة هي 66%، بنسيب هامش
FG_FILL = 0.62


def render(svg_path, size, out_png, trim=False):
    cmd = ["magick", "-background", "none", "-density", "600", svg_path,
           "-resize", "%dx%d" % (size, size), "-depth", "8"]
    if trim:
        cmd += ["-trim", "+repage"]
    cmd.append(out_png)
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def artwork_svg(src_svg, out_svg):
    """نسخة من الـSVG فيها اللوجو بس — من غير البلاطة وظلها."""
    text = open(src_svg, encoding="utf-8").read()
    group = re.search(r'<g id="logo".*?</g>', text, re.S)
    if not group:
        raise SystemExit('مفيش <g id="logo"> في الـSVG — مش هعرف أفصل اللوجو عن البلاطة')
    head = re.search(r"<svg[^>]*>", text).group(0)
    defs = re.search(r"<defs>.*?</defs>", text, re.S)
    body = (defs.group(0) + "\n" if defs else "") + group.group(0) + "\n"
    open(out_svg, "w", encoding="utf-8").write(head + "\n" + body + "</svg>\n")


def centered(png_path, canvas, fill):
    """الصورة في نص كانفاس مربّع بنسبة fill، بنفس النِّسَب ومن غير قص."""
    img = Image.open(png_path).convert("RGBA")
    target = max(1, int(round(canvas * fill)))
    scale = min(target / img.width, target / img.height)
    size = (max(1, int(round(img.width * scale))), max(1, int(round(img.height * scale))))
    img = img.resize(size, Image.LANCZOS)
    out = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    out.paste(img, ((canvas - img.width) // 2, (canvas - img.height) // 2), img)
    return out


def build(svg_path):
    tmp = tempfile.mkdtemp(prefix="icons-")
    art_svg = os.path.join(tmp, "art.svg")
    artwork_svg(svg_path, art_svg)

    master = os.path.join(tmp, "full-1024.png")
    render(svg_path, 1024, master)
    full = Image.open(master).convert("RGBA")

    # ويندوز + لينكس (نفس الملفات اللي tauri.conf.json بيشاور عليها)
    for name, size in WIN_PNG.items():
        render(svg_path, size, os.path.join(ICON_DIR, name))

    # ويندوز: ico متعدد المقاسات
    full.resize((256, 256), Image.LANCZOS).save(
        os.path.join(ICON_DIR, "icon.ico"), format="ICO", sizes=[(s, s) for s in ICO_SIZES])

    # ماك: icns (كل مقاس PNG جوه الحاوية)
    chunks = []
    for typ, size in ICNS_SIZES:
        buf = io.BytesIO()
        full.resize((size, size), Image.LANCZOS).save(buf, format="PNG")
        data = buf.getvalue()
        chunks.append(typ + len(data).to_bytes(4, "big") + data)
    body = b"".join(chunks)
    open(os.path.join(ICON_DIR, "icon.icns"), "wb").write(
        b"icns" + (8 + len(body)).to_bytes(4, "big") + body)

    # أندرويد
    art = os.path.join(tmp, "art-1024.png")
    render(art_svg, 1024, art, trim=True)
    for dens, legacy, layer in DENSITIES:
        d = os.path.join(RES, "mipmap-" + dens)
        os.makedirs(d, exist_ok=True)
        full.resize((legacy, legacy), Image.LANCZOS).save(os.path.join(d, "ic_launcher.png"))
        centered(art, layer, FG_FILL).save(os.path.join(d, "ic_launcher_foreground.png"))
        Image.new("RGBA", (layer, layer), (255, 255, 255, 255)).save(
            os.path.join(d, "ic_launcher_background.png"))


def build_listener_icon(svg_path):
    """أيقونة المستمع (exe بتاع الاستماع) — ico بس، نفس مقاسات التطبيق."""
    tmp = tempfile.mkdtemp(prefix="listener-icon-")
    master = os.path.join(tmp, "listener-1024.png")
    render(svg_path, 1024, master)
    img = Image.open(master).convert("RGBA")
    img.resize((256, 256), Image.LANCZOS).save(
        LISTENER_ICO, format="ICO", sizes=[(s, s) for s in ICO_SIZES])


if __name__ == "__main__":
    src = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SVG
    if not os.path.exists(src):
        raise SystemExit("مش لاقي ملف الـSVG: " + src)
    build(src)
    print("تم توليد أيقونات التطبيق من", src)
    if os.path.exists(LISTENER_SVG):
        build_listener_icon(LISTENER_SVG)
        print("تم توليد أيقونة المستمع من", LISTENER_SVG)
