"""بيولّد أيقونات برنامج التبرعات على شكل أيقونة «بسيط»: اللوجو على لوحة بيضاء
بأركان مستديرة.

اللوحة والأركان والهوامش متقاسة من أيقونة بسيط نفسها (src-tauri/icons/icon-512.png
في ريبو baseet_app):
  - اللوحة بتغطي الكانفس كله، لونها أبيض بانحدار خفيف جدًا لـ#F9FAFC تحت.
  - نصف قطر الأركان = 0.195 من الضلع (100/512).
  - هوامش المحتوى: 15% يمين/شمال، 7% فوق/تحت.

مفيش أي رسم جديد ولا شكل تاني: اللوجو الأصلي هو اللي بيتحجّم جوه اللوحة.
المقاسات الصغيرة (16/24) بتاخد مربع الإيدين بس (زي «بسيط» اللي بياخد الميزان
لوحده) لأن الكلام مش مقروء أصلًا بالبكسل المتاح.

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
RADIUS = 0.195          # من أيقونة بسيط: 100/512
PAD_X = 0.1504          # 77/512
PAD_Y = 0.0703          # 36/512
SYMBOL_PAD = 0.10       # هامش مربع الإيدين في المقاسات الصغيرة
ANDROID_SAFE = 0.64     # نسبة اللوجو من كانفس الأيقونة التكيفية (108dp)

# مقاسات أندرويد: (اسم المجلد، مقاس ic_launcher.png، مقاس الـforeground 108dp)
DENSITIES = [
    ('mipmap-mdpi', 48, 108),
    ('mipmap-hdpi', 72, 162),
    ('mipmap-xhdpi', 96, 216),
    ('mipmap-xxhdpi', 144, 324),
    ('mipmap-xxxhdpi', 192, 432),
]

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


def load_logo():
    """اللوجو الأصلي مع تبييض الخلفية (الـJPG أبيضها مش 255 بالظبط)."""
    img = Image.open(LOGO).convert('RGB')
    px = img.load()
    w, h = img.size
    out = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    opx = out.load()
    for y in range(h):
        for x in range(w):
            r, g, b = px[x, y]
            if r > 235 and g > 235 and b > 235:
                opx[x, y] = WHITE + (255,)
            else:
                opx[x, y] = (r, g, b, 255)
    return out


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


def symbol_crop(logo):
    """مربع الإيدين لوحده: أول بلوك محتوى في اللوجو (قبل صندوق الاسم)."""
    x0, y0, x1, y1 = content_box(logo)
    side = x1 - x0 + 1          # المربع عرضه = ارتفاعه
    return logo.crop((x0, y0, x1 + 1, min(y1 + 1, y0 + side)))


def fit(img, box_w, box_h):
    scale = min(box_w / img.size[0], box_h / img.size[1])
    return img.resize((max(1, round(img.size[0] * scale)), max(1, round(img.size[1] * scale))),
                      Image.LANCZOS)


def compose(art, canvas=CANVAS, pad_x=PAD_X, pad_y=PAD_Y):
    out = panel(canvas)
    inner = fit(art, canvas * (1 - 2 * pad_x), canvas * (1 - 2 * pad_y))
    out.alpha_composite(inner, ((canvas - inner.size[0]) // 2, (canvas - inner.size[1]) // 2))
    return out


def full_icon(logo):
    x0, y0, x1, y1 = content_box(logo)
    return compose(logo.crop((x0, y0, x1 + 1, y1 + 1)))


def symbol_icon(logo):
    sym = symbol_crop(logo)
    return compose(sym, pad_x=SYMBOL_PAD, pad_y=SYMBOL_PAD)


def android_foreground(logo, size):
    """الطبقة الأمامية: مربع الإيدين على شفاف، جوه المنطقة الآمنة."""
    out = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    sym = fit(symbol_crop(logo), size * ANDROID_SAFE, size * ANDROID_SAFE)
    out.alpha_composite(sym, ((size - sym.size[0]) // 2, (size - sym.size[1]) // 2))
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
    logo = load_logo()
    full = full_icon(logo)
    sym = symbol_icon(logo)

    written = []

    def save(img, size, path):
        img.resize((size, size), Image.LANCZOS).save(path)
        written.append((path, size))

    # ويندوز/لينكس (Tauri)
    save(full, 512, os.path.join(ICONS, 'icon.png'))
    save(full, 256, os.path.join(ICONS, '128x128@2x.png'))
    save(full, 128, os.path.join(ICONS, '128x128.png'))
    save(sym, 32, os.path.join(ICONS, '32x32.png'))
    try:
        full.resize((512, 512), Image.LANCZOS).save(os.path.join(ICONS, 'icon.icns'))
        written.append((os.path.join(ICONS, 'icon.icns'), 512))
    except Exception as exc:  # icns مش مستخدم في أي بناء حاليًا
        print('  ! icns skipped:', exc)

    # نفس تقسيم النسخة القديمة و«بسيط»: 16/24/32/48 مربع الإيدين (الكلام مش مقروء
    # بالبكسل ده)، ومن 64 وطالع اللوجو كامل مع «أمة واحدة».
    frames = {}
    for n in (16, 24, 32, 48):
        frames[n] = sym.resize((n, n), Image.LANCZOS)
    for n in (64, 128, 256):
        frames[n] = full.resize((n, n), Image.LANCZOS)
    write_ico(os.path.join(ICONS, 'icon.ico'), frames)
    written.append((os.path.join(ICONS, 'icon.ico'), sorted(frames)))

    # أندرويد: أيقونة قديمة + أيقونة تكيفية (خلفية + أمامية)
    for folder, legacy, fg in DENSITIES:
        d = os.path.join(ANDROID_RES, folder)
        save(sym, legacy, os.path.join(d, 'ic_launcher.png'))
        save(Image.new('RGBA', (fg, fg), WHITE + (255,)), fg,
             os.path.join(d, 'ic_launcher_background.png'))
        android_foreground(logo, fg).save(os.path.join(d, 'ic_launcher_foreground.png'))
        written.append((os.path.join(d, 'ic_launcher_foreground.png'), fg))

    for path, size in written:
        print('wrote %-70s %s' % (os.path.relpath(path, ROOT), size))

    # تحقق: كل إطار في الـICO مطابق للصورة المتوقعة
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
