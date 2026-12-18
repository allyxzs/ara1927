#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = "#facc15"; ACC2 = "#a3e635"; NAME = "Mocktail and Juice Builder"; N = "1927"; SHAPE = "citrus"
LEVELS = [70, 85, 45, 60, 92, 52]

def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def font(size):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def draw_units(d, x0, y0, w, h, t):
    n = len(LEVELS); slot = w / n
    for i, lv in enumerate(LEVELS):
        cx = x0 + slot * i + slot / 2
        anim = 0.85 + 0.15 * math.sin(t * 6.28 + i)
        fh = h * (lv / 100) * anim
        if SHAPE == "plate":
            ang = i * 2.4; px = x0 + w/2 + math.cos(ang) * w * 0.30; py = y0 + h/2 + math.sin(ang) * h * 0.32
            r = 16 + lv * 0.35
            d.ellipse([px-r, py-r, px+r, py+r], fill=rgb(ACC) if i % 2 == 0 else rgb(ACC2))
        elif SHAPE == "pod":
            bw = slot * 0.62
            d.rounded_rectangle([cx-bw/2, y0+h-fh, cx+bw/2, y0+h], radius=max(4,min(int(bw/2)-2,int(fh/2))), fill=rgb(ACC) if i % 2 == 0 else rgb(ACC2))
            d.ellipse([cx-7, y0+h-fh+14, cx+7, y0+h-fh+42], fill=(8,10,16))
        elif SHAPE == "scale":
            bw = slot * 0.7
            d.polygon([(cx-bw/2, y0+h-fh), (cx+bw/2, y0+h-fh), (cx+bw/4, y0+h), (cx-bw/4, y0+h)], fill=rgb(ACC) if i % 2 == 0 else rgb(ACC2))
            d.line([cx, y0+10, cx, y0+h-fh], fill=(220,230,240), width=3)
        elif SHAPE == "citrus":
            r = slot * 0.36
            d.ellipse([cx-r, y0+h-2*r, cx+r, y0+h], outline=rgb(ACC), width=6)
            d.pieslice([cx-r+8, y0+h-2*r+8, cx+r-8, y0+h-8], start=0, end=360*lv/100*anim, fill=rgb(ACC2))
        else:  # glass
            bw = slot * 0.58
            d.rounded_rectangle([cx-bw/2, y0, cx+bw/2, y0+h], radius=14, outline=(220,230,240), width=4)
            d.rounded_rectangle([cx-bw/2+6, y0+h-fh, cx+bw/2-6, y0+h-6], radius=10, fill=rgb(ACC) if i % 2 == 0 else rgb(ACC2))
            d.ellipse([cx-bw/2+6, y0+h-fh-12, cx+bw/2-6, y0+h-fh+12], fill=(245,240,220))

def frame(t, W=1200, H=750):
    img = Image.new("RGB", (W, H), (8, 10, 16)); d = ImageDraw.Draw(img, "RGBA")
    for i in range(90):
        d.ellipse([-260+i*4, -320+i*3, 340+i*4, 280+i*3], fill=rgb(ACC)+(3,))
    d.text((56, 44), "ARA " + N, font=font(26), fill=rgb(ACC))
    d.text((56, 84), NAME, font=font(52), fill=(242, 245, 249))
    d.rounded_rectangle([56, 180, W-56, 560], radius=30, fill=(255,255,255,18), outline=(255,255,255,40), width=2)
    if SHAPE == "plate":
        d.ellipse([W/2-190, 205, W/2+190, 535], outline=(230,235,245), width=6)
        d.arc([W/2-150, 235, W/2+150, 505], start=200, end=520, fill=rgb(ACC), width=16)
    draw_units(d, 110, 230, W-220, 280, t)
    for i, lv in enumerate(LEVELS[:4]):
        x = 56 + i * ((W-112)//4)
        d.rounded_rectangle([x, 590, x+(W-140)//4, 690], radius=20, fill=(255,255,255,16), outline=(255,255,255,36), width=2)
        d.text((x+22, 612), str(int(lv)), font=font(40), fill=rgb(ACC))
    return img

if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.25).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/8).resize((800, 500)) for i in range(8)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=220, loop=0)
    print("assets ok")
