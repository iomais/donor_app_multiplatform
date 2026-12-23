"""بيولّد أيقونات برنامج التبرعات على شكل أيقونة «بسيط»: الإيدين على لوحة بيضاء
بأركان مستديرة.

اللوحة والأركان والهوامش متقاسة من أيقونة بسيط نفسها (src-tauri/icons/icon-512.png
في ريبو baseet_app):
  - اللوحة بتغطي الكانفس كله، لونها أبيض بانحدار خفيف جدًا لـ#F9FAFC تحت.
  - نصف قطر الأركان = 0.195 من الضلع (100/512).
  - هوامش المحتوى: 15% يمين/شمال، 7% فوق/تحت (77 و36 من 512).

الرسمة = الإيدين بس، مقصوصة من اللوجو الأصلي assets/images/logo_default.jpg:
بنشيل إطار اللوجو الأزرق (12 بكسل) وصندوق الاسم، فمافيش أي إطار ولا كلام
جوه الأيقونة. مفيش أي رسم جديد — كل المقاسات ناتجة من تحجيم نفس القصّة.

الاستخدام:  python3 tools/make_icons.py
"""
import os
import struct
import sys

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOGO = os.path.join(ROOT, 'assets', 'images', 'logo_default.jpg')
ICONS = os.path.join(ROOT, 'desktop', 'src-tauri', 'icons')
ANDROID_RES = os.path.join(ROOT, 'android', 'app', 'src', 'main', 'res')

CANVAS = 512
RADIUS = 0.195      # من أيقونة بسيط: 100/512
PAD_X = 0.1504      # 77/512
PAD_Y = 0.0703      # 36/512
FRAME = 13          # سمك إطار اللوجو + 1، عشان الإطار يختفي من القصّة
# أندرويد: نسبة الرسمة من كانفس الأيقونة التكيفية (108dp). المنطقة المرئية 72dp
# والمنطقة الآمنة 66dp؛ 0.55 = 59dp، يعني الإيدين بياخدوا ~82% من الدايرة الظاهرة
# (نفس فكرة أيقونة الديسكتوب: الرسمة أعرض من صندوق بسيط وتملأ الارتفاع).
ANDROID_ART = 0.55

DENSITIES = [
    ('mipmap-mdpi', 48, 108),
    ('mipmap-hdpi', 72, 162),
    ('mipmap-xhdpi', 96, 216),
    ('mipmap-xxhdpi', 144, 324),
    ('mipmap-xxxhdpi', 192, 432),
]

ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
WHITE = (255, 255, 255)
BOTTOM = (249, 250, 252)


def panel(size=CANVAS):
    """لوحة بيضاء بأركان مستديرة، بانحدار خفيف تحت زي أيقونة بسيط."""
    img = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    grad = Image.new('RGBA', (size, size), WHITE + (255,))
    gpx = grad.load()
    start = int(size * 0.75)
    for y in range(start, size):
        t = (y - start) / max(1, size - 1 - start)
        c = tuple(round(WHITE[i] + (BOTTOM[i] - WHITE[i]) * t) for i in range(3))
        for x in range(size):
            gpx[x, y] = c + (255,)
    mask = Image.new('L', (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, size - 1, size - 1], radius=int(round(size * RADIUS)), fill=255
    )
    img.paste(grad, (0, 0), mask)
    return img


def content_box(img):
    w, h = img.size
    px = img.load()
    x0, y0, x1, y1 = w, h, -1, -1
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 20 and not (r > 235 and g > 235 and b > 235):
                x0 = min(x0, x); x1 = max(x1, x); y0 = min(y0, y); y1 = max(y1, y)
    return x0, y0, x1, y1


def frame_inset(square):
    """حدود المنطقة الداخلية: بنشيل خط الإطار من كل ناحية.

    الإطار = أول/آخر مجموعة صفوف (أو أعمدة) عرضها كامل تقريبًا.
    """
    w, h = square.size
    px = square.load()

    def row_fill(y):
        n = 0
        for x in range(w):
            r, g, b, a = px[x, y]
            if a > 20 and not (r > 235 and g > 235 and b > 235):
                n += 1
        return n / w

    def col_fill(x):
        n = 0
        for y in range(h):
            r, g, b, a = px[x, y]
            if a > 20 and not (r > 235 and g > 235 and b > 235):
                n += 1
        return n / h

    rows = [row_fill(y) > 0.8 for y in range(h)]
    cols = [col_fill(x) > 0.8 for x in range(w)]

    def run_start(flags):
        for i, f in enumerate(flags):
            if f:
                return i
        return None

    def run_end(flags):
        for i in range(len(flags) - 1, -1, -1):
            if flags[i]:
                return i
        return None

    top = 0
    ts = run_start(rows)
    if ts is not None:
        i = ts
        while i < h and rows[i]:
            i += 1
        top = i
    bottom = h
    be = run_end(rows)
    if be is not None:
        i = be
        while i >= 0 and rows[i]:
            i -= 1
        bottom = i + 1
    left = 0
    ls = run_start(cols)
    if ls is not None:
        i = ls
        while i < w and cols[i]:
            i += 1
        left = i
    right = w
    re = run_end(cols)
    if re is not None:
        i = re
        while i >= 0 and cols[i]:
            i -= 1
        right = i + 1
    return left, top, right, bottom


def artwork():
    """الإيدين بس: قصّة مربعة من اللوجو الأصلي، من غير إطار ولا اسم."""
    logo = Image.open(LOGO).convert('RGBA')
    x0, y0, x1, y1 = content_box(logo)
    side = x1 - x0 + 1                       # مربع الإيدين عرضه = ارتفاعه
    square = logo.crop((x0, y0, x1 + 1, min(y1 + 1, y0 + side)))
    left, top, right, bottom = frame_inset(square)
    art = square.crop((left, top, right, bottom))
    # تبييض الخلفية: أبيض الـJPG مش 255 بالظبط، وده كان هيبان على اللوحة
    px = art.load()
    for y in range(art.size[1]):
        for x in range(art.size[0]):
            r, g, b, a = px[x, y]
            if r > 235 and g > 235 and b > 235:
                px[x, y] = WHITE + (255,)
    return art


def fit(img, box_w, box_h):
    scale = min(box_w / img.size[0], box_h / img.size[1])
    return img.resize((max(1, round(img.size[0] * scale)), max(1, round(img.size[1] * scale))),
                      Image.LANCZOS)


def compose(art, canvas=CANVAS):
    """اللوحة + الرسمة بتملأ ارتفاع صندوق رسمة بسيط (36..474 من 512) ومتمركزة.

    الرسمة مربعة، فبتملأ الارتفاع وتبقى أعرض من صندوق بسيط — ده اختياره هو
    (أكبر وأوضح من نسخة «جوّه الصندوق»).
    """
    out = panel(canvas)
    box_h = canvas * (1 - 2 * PAD_Y)
    scale = box_h / art.size[1]
    inner = art.resize((max(1, round(art.size[0] * scale)), max(1, round(box_h))), Image.LANCZOS)
    out.alpha_composite(inner, ((canvas - inner.size[0]) // 2, (canvas - inner.size[1]) // 2))
    return out


def android_foreground(art, size):
    """الطبقة الأمامية: الإيدين على شفاف، جوه المنطقة الآمنة."""
    out = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    inner = fit(art, size * ANDROID_ART, size * ANDROID_ART)
    out.alpha_composite(inner, ((size - inner.size[0]) // 2, (size - inner.size[1]) // 2))
    return out


def bmp_frame(img):
    """إطار ICO بصيغة BMP: رأس 40 بايت + بكسل BGRA من تحت لفوق + قناع شفافية."""
    img = img.convert('RGBA')
    w, h = img.size
    px = img.load()
    xor = bytearray()
    for y in range(h - 1, -1, -1):
        for x in range(w):
            r, g, b, a = px[x, y]
            xor += bytes((b, g, r, a))
    mask_row = ((w + 31) // 32) * 4
    and_mask = bytearray()
    for y in range(h - 1, -1, -1):
        row = bytearray(mask_row)
        for x in range(w):
            if px[x, y][3] == 0:
                row[x // 8] |= 0x80 >> (x % 8)
        and_mask += row
    header = struct.pack('<IiiHHIIiiII', 40, w, h * 2, 1, 32, 0, len(xor) + len(and_mask), 0, 0, 0, 0)
    return bytes(header) + bytes(xor) + bytes(and_mask)


def write_ico(path, frames):
    sizes = sorted(frames)
    images = [bmp_frame(frames[n]) for n in sizes]
    header = struct.pack('<HHH', 0, 1, len(sizes))
    offset = len(header) + 16 * len(sizes)
    entries = b''
    for n, data in zip(sizes, images):
        entries += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    with open(path, 'wb') as fh:
        fh.write(header + entries + b''.join(images))


def main():
    art = artwork()
    icon = compose(art)
    written = []

    def save(img, size, path):
        img.resize((size, size), Image.LANCZOS).save(path)
        written.append((path, size))

    # ويندوز/لينكس (Tauri): كل المقاسات بنفس الأيقونة (لوحة + إيدين)
    save(icon, 512, os.path.join(ICONS, 'icon.png'))
    save(icon, 256, os.path.join(ICONS, '128x128@2x.png'))
    save(icon, 128, os.path.join(ICONS, '128x128.png'))
    save(icon, 32, os.path.join(ICONS, '32x32.png'))
    try:
        icon.resize((512, 512), Image.LANCZOS).save(os.path.join(ICONS, 'icon.icns'))
        written.append((os.path.join(ICONS, 'icon.icns'), 512))
    except Exception as exc:  # icns مش مستخدم في أي بناء حاليًا
        print('  ! icns skipped:', exc)

    frames = {n: icon.resize((n, n), Image.LANCZOS) for n in ICO_SIZES}
    write_ico(os.path.join(ICONS, 'icon.ico'), frames)
    written.append((os.path.join(ICONS, 'icon.ico'), sorted(frames)))

    # أندرويد: أيقونة قديمة (لوحة + إيدين) + أيقونة تكيفية (خلفية بيضاء + إيدين)
    for folder, legacy, fg in DENSITIES:
        d = os.path.join(ANDROID_RES, folder)
        save(icon, legacy, os.path.join(d, 'ic_launcher.png'))
        save(Image.new('RGBA', (fg, fg), WHITE + (255,)), fg,
             os.path.join(d, 'ic_launcher_background.png'))
        android_foreground(art, fg).save(os.path.join(d, 'ic_launcher_foreground.png'))
        written.append((os.path.join(d, 'ic_launcher_foreground.png'), fg))

    for path, size in written:
        print('wrote %-70s %s' % (os.path.relpath(path, ROOT), size))

    ico = Image.open(os.path.join(ICONS, 'icon.ico'))
    got = sorted(s[0] for s in ico.info.get('sizes', []))
    ok = got == sorted(frames)
    print('ico sizes', got, 'ok' if ok else 'MISMATCH')
    for n in sorted(frames):
        im = Image.open(os.path.join(ICONS, 'icon.ico'))
        im.size = (n, n)
        im.load()
        same = im.convert('RGBA').tobytes() == frames[n].tobytes()
        print('  %3d %s' % (n, 'ok' if same else 'DIFFERENT'))
        ok = ok and same
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
