#!/usr/bin/env python3
"""The front of the V-Synth XT for the PANEL page -> art/panel.z (1280 x 628 RGB, deflated): the parts the page uses, spread over MPC's screen, in the
materials and colours of Zerosize Audio's own drawing of the panel (crates/plugin/src/skin). Places come from layout/layout.txt through build/panel.json."""
import json, math, os, random, zlib
import cairocffi as cairo
from PIL import Image, ImageFont, ImageDraw
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); W, H = 1280, 628; S = 2
E = {i: (t, l, x, y, w, h) for _, i, t, l, x, y, w, h in json.load(open(R + "/build/panel.json"))}
sf = cairo.ImageSurface(cairo.FORMAT_RGB24, W * S, H * S); c = cairo.Context(sf); c.scale(S, S)
def lin(x0, y0, x1, y1, *st):
    g = cairo.LinearGradient(x0, y0, x1, y1)
    for o, r, gr, b in st: g.add_color_stop_rgb(o, r / 255, gr / 255, b / 255)
    return g
def rr(x, y, w, h, r): c.new_path(); c.arc(x + w - r, y + r, r, -math.pi / 2, 0); c.arc(x + w - r, y + h - r, r, 0, math.pi / 2); c.arc(x + r, y + h - r, r, math.pi / 2, math.pi); c.arc(x + r, y + r, r, math.pi, 1.5 * math.pi); c.close_path()
def rad(x, y, r, *st):
    g = cairo.RadialGradient(x - r * .3, y - r * .4, r * .05, x, y, r)
    for o, a, b, d in st: g.add_color_stop_rgb(o, a / 255, b / 255, d / 255)
    return g
def disc(x, y, r, src): c.arc(x, y, r, 0, 7); c.set_source(src) if not isinstance(src, tuple) else c.set_source_rgb(*[v / 255 for v in src]); c.fill()
T = []
def label(s, x, y, z=22, a="m"): T.append((s, x, y, z, a))
# faceplate
c.set_source(lin(0, 0, 0, H, (0, 30, 31, 35), (1, 18, 19, 22))); c.paint()
random.seed(4)
for y in range(0, H): c.set_source_rgba(*((1, 1, 1) if random.random() > .5 else (0, 0, 0)), random.random() * .035); c.rectangle(0, y, W, 1); c.fill()
def key(i, l=None, lens=False, z=22):
    _, _, x, y, w, h = E[i]; rr(x - 3, y - 3, w + 6, h + 6, 8); c.set_source_rgb(.62, .62, .65); c.set_line_width(1.6); c.stroke(); rr(x - 1.5, y - 1.5, w + 3, h + 3, 7); c.set_source_rgb(.03, .03, .04); c.fill()
    rr(x, y, w, h, 6); c.set_source(lin(0, y, 0, y + h, (0, 70, 72, 78), (1, 44, 45, 50))); c.fill(); rr(x + .8, y + .8, w - 1.6, h - 1.6, 5.4); c.set_source(lin(0, y, 0, y + h, (0, 118, 120, 126), (.25, 62, 64, 70), (1, 34, 35, 39))); c.set_line_width(1.3); c.stroke()
    if lens: lw, lh = w * .54, h * .36; rr(x + (w - lw) / 2, y + (h - lh) / 2, lw, lh, lh * .48); c.set_source(lin(0, y, 0, y + h, (0, 40, 6, 6), (1, 74, 14, 13))); c.fill_preserve(); c.set_source_rgb(.09, .02, .02); c.set_line_width(1.4); c.stroke()
    if l: label(l, x + w / 2, y - 14, z)
def knob(i, l=None):
    _, _, x, y, w, h = E[i]; cx, cy, r = x + w / 2, y + h / 2, w / 2
    for k in range(25):
        a = math.radians(-135 + 270 * k / 24); big = k % 4 == 0; c.move_to(cx + math.sin(a) * r * .80, cy - math.cos(a) * r * .80); c.line_to(cx + math.sin(a) * r * (1.0 if big else .93), cy - math.cos(a) * r * (1.0 if big else .93)); c.set_source_rgb(.93, .93, .9); c.set_line_width(2.4 if big else 1.6); c.stroke()
    disc(cx, cy + 3, r * .76, (8, 8, 9)); disc(cx, cy, r * .74, rad(cx, cy, r * .74, (0, 66, 67, 72), (.7, 26, 27, 30), (1, 14, 14, 16)))
    for k in range(48): a = k * math.pi / 24; c.move_to(cx + math.cos(a) * r * .66, cy + math.sin(a) * r * .66); c.line_to(cx + math.cos(a) * r * .74, cy + math.sin(a) * r * .74); c.set_source_rgba(0, 0, 0, .55); c.set_line_width(1.6); c.stroke()
    disc(cx, cy, r * .47, (12, 12, 13)); disc(cx, cy, r * .45, rad(cx, cy, r * .5, (0, 250, 250, 250), (.35, 205, 206, 208), (.8, 132, 133, 137), (1, 92, 93, 97)))
    if l: label(l, cx, y - 14)
def dial(i):
    _, _, x, y, w, h = E[i]; cx, cy, r = x + w / 2, y + h / 2, w / 2; disc(cx, cy + 2, r, (6, 6, 7)); disc(cx, cy, r * .97, rad(cx, cy, r, (0, 58, 59, 63), (.75, 30, 31, 34), (1, 17, 17, 19)))
    for k in range(48): a = k * math.pi / 24; c.move_to(cx + math.cos(a) * r * .88, cy + math.sin(a) * r * .88); c.line_to(cx + math.cos(a) * r * .97, cy + math.sin(a) * r * .97); c.set_source_rgba(0, 0, 0, .5); c.set_line_width(2); c.stroke()
    disc(cx, cy, r * .82, rad(cx, cy, r * .85, (0, 48, 49, 53), (1, 27, 28, 31)))
def arrow(i, d):
    _, _, x, y, w, h = E[i]; cx, cy, z = x + w / 2, y - 14, 9; p = {"u": ((0, -z), (z, z * .8), (-z, z * .8)), "d": ((0, z), (z, -z * .8), (-z, -z * .8)), "l": ((-z, 0), (z * .8, -z), (z * .8, z)), "r": ((z, 0), (-z * .8, -z), (-z * .8, z))}[d]; c.move_to(cx + p[0][0], cy + p[0][1]); [c.line_to(cx + a, cy + b) for a, b in p[1:]]; c.close_path(); c.set_source_rgb(.93, .93, .9); c.fill()
# screen surround
c.set_source(lin(0, 0, 0, 480, (0, 56, 57, 63), (1, 40, 41, 46))); rr(310, -20, 660, 512, 12); c.fill(); c.set_source_rgb(.02, .02, .025); c.rectangle(316, 0, 648, 484); c.fill()
knob("inp", "INPUT"); knob("vol", "VOLUME")
for i, l in (("vcard", "V-CARD"), ("preview", "PREVIEW"), ("keypad", "KEY PAD")): key(i, l)
for n in range(10): key("n%d" % (n + 1), str(n + 1), True)
key("bankdn", "BANK-", True); key("bankup", "BANK+", True)
for i, l in (("mode", "MODE"), ("ctrl", "CTRL"), ("exit", "EXIT"), ("dec", "DEC"), ("inc", "INC"), ("shift", "SHIFT")): key(i, l)
for i, d in (("up", "u"), ("left", "l"), ("down", "d"), ("right", "r")): key(i); arrow(i, d)
dial("dial"); _, _, x, y, w, h = E["dial"]; label("VALUE", x + w / 2, y - 16)
_, _, x, y, w, h = E["card"]; rr(x - 4, y - 4, w + 8, h + 8, 5); c.set_source(lin(0, y, 0, y + h, (0, 66, 67, 72), (1, 38, 39, 43))); c.fill(); rr(x + 2, y + 2, w - 4, h - 4, 3); c.set_source_rgb(.01, .01, .012); c.fill(); label("PC CARD", x + w / 2, y - 15)
dial("lcdc"); _, _, x, y, w, h = E["lcdc"]; label("LCD CONT", x + w / 2 + 6, y - 14, 20)
_, _, x, y, w, h = E["power"]; rr(x, y, w, h, 7); c.set_source_rgb(.03, .03, .035); c.fill(); rr(x + 5, y + 5, w - 10, h - 10, 4); c.set_source(lin(0, y, 0, y + h, (0, 12, 12, 13), (.48, 34, 34, 37), (.5, 58, 59, 63), (1, 20, 20, 22))); c.fill(); label("POWER", x + w / 2, y - 14)
for k, l in enumerate(("PEAK", "MIDI", "USB")): cy = 384 + 34 * k; disc(1148, cy, 12, (150, 150, 154)); disc(1148, cy, 9.5, (20, 20, 22)); disc(1148, cy, 8, ((70, 16, 13), (66, 45, 12), (66, 45, 12))[k]); label(l, 1130, cy, 20, "r")
for i in range(8): knob("e%d" % (i + 1)); _, _, x, y, w, h = E["e%d" % (i + 1)]; label("E%d" % (i + 1), x - 6, y + 14, 24, "m")
c.set_source_rgb(.01, .01, .012); c.set_line_width(2); c.move_to(0, 497); c.line_to(W, 497); c.stroke(); c.set_source_rgba(1, 1, 1, .09); c.set_line_width(1); c.move_to(0, 499); c.line_to(W, 499); c.stroke()
im = Image.frombytes("RGBX", sf.get_data() and (W * S, H * S), bytes(sf.get_data()), "raw", "BGRX").convert("RGB"); d = ImageDraw.Draw(im)
for s, x, y, z, a in T: d.text((x * S, y * S), s, font=ImageFont.truetype(R + "/art/RobotoCondensed-Bold.ttf", z * S), fill=(236, 236, 230), anchor=a + "m")
im = im.resize((W, H), Image.LANCZOS); im.save(R + "/build/panel.png"); z = zlib.compressobj(9, 8, -15); open(R + "/art/panel.z", "wb").write(z.compress(im.tobytes()) + z.flush())
