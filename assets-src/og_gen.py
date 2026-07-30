"""Generate the 1200x630 Open Graph share image from the hero.
Run: python assets-src/og_gen.py  ->  static/img/og.jpg
"""
from PIL import Image, ImageDraw, ImageFont

W, H = 1200, 630
IVORY = (247, 243, 233)
GOLD = (212, 175, 55)
GREEN = (18, 63, 42)
BEADS = [(193, 39, 45), (247, 148, 29), (212, 175, 55), (0, 154, 68), (0, 87, 183)]

FONTS = {
    "georgia": "C:/Windows/Fonts/georgia.ttf",
    "georgiab": "C:/Windows/Fonts/georgiab.ttf",
    "georgiai": "C:/Windows/Fonts/georgiai.ttf",
    "seguisb": "C:/Windows/Fonts/seguisb.ttf",
}


def font(key, size):
    try:
        return ImageFont.truetype(FONTS[key], size)
    except Exception:
        return ImageFont.load_default()


# --- Background: cover-resize the hero, then centre-crop to 1200x630 ---
hero = Image.open("static/img/hero.png").convert("RGB")
scale = max(W / hero.width, H / hero.height)
nw, nh = round(hero.width * scale), round(hero.height * scale)
hero = hero.resize((nw, nh), Image.LANCZOS)
left, top = (nw - W) // 2, (nh - H) // 2
base = hero.crop((left, top, left + W, top + H)).convert("RGBA")

# --- Green gradient overlay: strong on the left for text legibility ---
grad = Image.new("RGBA", (W, H), (0, 0, 0, 0))
gd = ImageDraw.Draw(grad)
for x in range(W):
    t = x / W
    a = int(246 * (1 - t) ** 1.35 + 18)
    gd.line([(x, 0), (x, H)], fill=(*GREEN, a))
base = Image.alpha_composite(base, grad)
draw = ImageDraw.Draw(base)


def tracked(pos, text, fnt, fill, spacing):
    x, y = pos
    for ch in text:
        draw.text((x, y), ch, font=fnt, fill=fill)
        x += draw.textlength(ch, font=fnt) + spacing


def wrap(text, fnt, maxw):
    words, lines, cur = text.split(), [], ""
    for w in words:
        t = (cur + " " + w).strip()
        if draw.textlength(t, font=fnt) <= maxw:
            cur = t
        else:
            lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines


# --- Eyebrow label ---
tracked((74, 92), "BRANDZA COMMUNICATIONS", font("seguisb", 22), GOLD, 6)

# --- Headline ---
hf = font("georgiab", 70)
y = 148
for line in wrap("Storytelling with royal presence.", hf, 640):
    draw.text((72, y), line, font=hf, fill=IVORY)
    y += 80

# --- Tagline ---
dot = "  ·  "
draw.text((74, y + 10), f"Memorable{dot}Laughter{dot}Inspiring", font=font("georgiai", 31), fill=GOLD)

# --- Domain ---
draw.text((74, 538), "brandza.africa", font=font("seguisb", 27), fill=IVORY)

# --- Ndebele-beadwork bottom bar ---
bw, y0 = 28, H - 10
for i, x in enumerate(range(0, W, bw)):
    draw.rectangle([x, y0, x + bw, H], fill=BEADS[i % len(BEADS)])

base.convert("RGB").save("static/img/og.jpg", "JPEG", quality=88)
print("saved static/img/og.jpg", base.size)
