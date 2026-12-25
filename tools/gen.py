#!/usr/bin/env python3
"""VXT: layout/layout.txt (where every control sits: the one placement file) + the lists below (what they are)
-> params.json, layout.conf, vst.json (the MPC side: invisible knobs under the drawn ones) and plugin/src/gen.rs (what is drawn and touched)."""
import json, os, re
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); J = lambda *a: os.path.join(R, *a); os.makedirs(J("build"), exist_ok=True)
VER = open(J("VERSION")).read().strip(); REPO = "VXT"
PAGES = ["HOME", "PATCHES", "OSC 1", "OSC 2", "PITCH", "MOD", "COSM 1", "COSM 2", "AMP", "FX", "MATRIX", "ARP", "CTRL", "ANALYZER", "PANEL", "SETUP"]
N = lambda k, n, lo=0, hi=127, d=0: dict(key=k, name=n, min=lo, max=hi, default=d, display="int", dynamic_display=True)
O = lambda k, n, o, d=0: dict(key=k, name=n, options=o, default=d, qlink_ticks=3)
OO = ["OFF", "ON"]; LFO = ["TRI", "SIN", "SAW", "SQR", "TRP", "S&H", "RND", "CHS"]
ANA = ["SAW", "SQUARE", "TRIANGLE", "SINE", "RAMP", "JUNO", "HQ-SAW", "HQ-SQUARE", "NOISE", "LA-SAW", "LA-SQUARE", "SUPER-SAW", "FEEDBACK", "X-MOD"]
src = open(J("upstream/crates/engine/src/synth_state.rs")).read()
names = lambda c: [x.upper() for x in re.findall(r'"([^"]+)"', re.search(r"pub const %s: &\[&str\] = &\[(.*?)\];" % c, src, re.S).group(1))]
COSM, MFX, CHO, REV = names("COSM_TYPES"), names("MFX_TYPES"), names("CHORUS_TYPES"), names("REVERB_TYPES")
ml = open(J("plugin/src/up/matrix_labels.rs")).read(); lab = lambda c: re.findall(r'l\("([^"]*)",', re.search(r"const %s: .*?= \[(.*?)\n\];" % c, ml, re.S).group(1)); SRC, DST = lab("SOURCES"), lab("DESTS"); assert (len(SRC), len(DST)) == (109, 79)
# ---- host parameters. Never reorder (params.lock)
P = [O("inst", "VXT", [str(i) for i in range(1, 9)]), O("view", "VIEW", ["Main", "List", "Pcm", "Ext"]), dict(key="wheel", name="LIST", min=0, max=100, default=50, dynamic_display=True), dict(N("preset", "PRESET", 0, 511), nudge_pct=2)]
for i in range(8): P.append(N("h%d" % (i + 1), "HOME E%d" % (i + 1), -63, 127))
for o in (1, 2):
    q = "o%d" % o; w = "OSC %d " % o
    P += [O(q + "sw", w + "SWITCH", OO, 1), O(q + "type", w + "TYPE", ["ANALOG", "PCM", "EXT IN"]), O(q + "ana", w + "WAVE", ANA), dict(N(q + "pcm", w + "PCM WAVE", 0, 511), nudge_pct=1), O(q + "vari", w + "VARIPHRASE", OO), O(q + "tempo", w + "TEMPO SYNC", OO), O(q + "robot", w + "ROBOT VOICE", OO)]
    P += [N(q + k, w + n, lo, hi, d) for k, n, lo, hi, d in (("coarse", "COARSE", -48, 48, 0), ("fine", "FINE", -50, 50, 0), ("pitch", "PITCH", -63, 63, 0), ("level", "LEVEL", 0, 127, 127), ("pw", "PW / MOD", -63, 63, 0), ("fat", "FAT", 0, 127, 0), ("detune", "DETUNE", -63, 63, 0), ("impact", "IMPACT", 0, 40, 0), ("sublvl", "SUB LEVEL", 0, 127, 0), ("suboct", "SUB OCTAVE", 0, 3, 0), ("time", "TIME", -63, 63, 0), ("formant", "FORMANT", -63, 63, 0),
        ("pitlfo", "PITCH LFO", -63, 63, 0), ("pitenv", "PITCH ENV", -63, 63, 0), ("pwlfo", "PW LFO", -63, 63, 0), ("pwenv", "PW ENV", -63, 63, 0), ("timelfo", "TIME LFO", -63, 63, 0), ("timeenv", "TIME ENV", -63, 63, 0), ("frmlfo", "FORMANT LFO", -63, 63, 0), ("frmenv", "FORMANT ENV", -63, 63, 0), ("rate", "LFO RATE", 0, 127, 64), ("delay", "LFO DELAY", 0, 127, 0), ("pa", "PITCH ATTACK", 0, 127, 0), ("pd", "PITCH DECAY", 0, 127, 0), ("ps", "PITCH SUSTAIN", 0, 127, 127), ("pr", "PITCH RELEASE", 0, 127, 0))]
    P += [O(q + "lfo", w + "LFO WAVE", LFO), O(q + "sync", w + "LFO KEY SYNC", OO)]
P += [O("struct", "STRUCTURE", ["1 SERIES", "2 DUAL", "3 PARALLEL"]), O("modsw", "MOD SWITCH", OO), O("modtype", "MOD TYPE", names("MOD_TYPES")), N("modlvl", "MOD ORIGINAL LEVEL"), N("modatk", "ENV RING ATTACK"), N("modrel", "ENV RING RELEASE")]
P += [N("oct", "OCTAVE SHIFT", -3, 3), N("coarse", "COARSE TUNE", -48, 48), N("fine", "FINE TUNE", -50, 50), N("porta", "PORTA TIME"), N("bendup", "BEND UP", 0, 48, 2), N("benddn", "BEND DOWN", 0, 48, 2), O("poly", "MONO / POLY", ["MONO", "POLY"], 1), O("legato", "LEGATO", OO), O("portasw", "PORTAMENTO", OO), O("arpsw", "ARPEGGIO", OO), O("arphold", "ARP HOLD", OO), dict(N("tempo", "TEMPO", 200, 2500, 1200), nudge_pct=1)]
for c in (1, 2):
    q = "c%d" % c; w = "COSM %d " % c
    P += [O(q + "sw", w + "SWITCH", OO), O(q + "type", w + "TYPE", COSM)] + [N(q + "p%d" % i, w + "PARAM %d" % i, -100, 127) for i in range(1, 9)] + [N(q + k, w + n, 0, 127, d) for k, n, d in (("a", "ATTACK", 0), ("d", "DECAY", 0), ("s", "SUSTAIN", 127), ("r", "RELEASE", 0), ("rate", "LFO RATE", 64), ("delay", "LFO DELAY", 0))] + [O(q + "lfo", w + "LFO WAVE", LFO), O(q + "sync", w + "LFO KEY SYNC", OO)]
P += [O("asw", "AMP SWITCH", OO, 1)] + [N(k, "AMP " + n, lo, hi, d) for k, n, lo, hi, d in (("alevel", "LEVEL", 0, 127, 127), ("apan", "PAN", 0, 127, 64), ("aa", "ATTACK", 0, 127, 0), ("ad", "DECAY", 0, 127, 0), ("as", "SUSTAIN", 0, 127, 127), ("ar", "RELEASE", 0, 127, 0), ("amfx", "MFX SEND", 0, 127, 127), ("acho", "CHORUS SEND", 0, 127, 0), ("arev", "REVERB SEND", 0, 127, 0), ("arate", "LFO RATE", 0, 127, 64), ("adelay", "LFO DELAY", 0, 127, 0), ("alfod", "LEVEL LFO", -63, 63, 0))] + [O("alfo", "AMP LFO WAVE", LFO), O("async", "AMP LFO KEY SYNC", OO)]
P += [O("msw", "MFX SWITCH", OO), O("mtype", "MFX TYPE", MFX), N("mlevel", "MFX LEVEL"), N("mcho", "MFX TO CHORUS"), N("mrev", "MFX TO REVERB")] + [N("mp%d" % i, "MFX PARAM %d" % i) for i in range(1, 7)]
P += [O("csw", "CHORUS SWITCH", OO), O("ctype", "CHORUS TYPE", CHO), N("clevel", "CHORUS LEVEL"), N("crev", "CHORUS TO REVERB")] + [N("cp%d" % i, "CHORUS PARAM %d" % i) for i in range(1, 5)]
P += [O("rsw", "REVERB SWITCH", OO), O("rtype", "REVERB TYPE", REV), N("rlevel", "REVERB LEVEL")] + [N("rp%d" % (i + 1), "REVERB " + n) for i, n in enumerate(("TIME", "HF DAMP", "PRE DELAY", "TONE", "PARAM 5"))]
for i in range(1, 9): P += [N("x%dsrc" % i, "MATRIX %d SOURCE" % i, 0, 108), N("x%dd1" % i, "MATRIX %d DEST 1" % i, 0, 78), N("x%ds1" % i, "MATRIX %d SENS 1" % i, -63, 63), N("x%dd2" % i, "MATRIX %d DEST 2" % i, 0, 78), N("x%ds2" % i, "MATRIX %d SENS 2" % i, -63, 63)]
P += [O("motif", "ARP MOTIF", ["UP", "DOWN", "UP&DOWN", "RANDOM", "NOTE-ORDER", "RHYTHM", "PHRASE", "AUTO"]), O("agrid", "ARP GRID", ["1/4", "1/8", "1/8.", "1/16", "1/16.", "1/32"], 3), N("aoct", "ARP OCTAVES", -3, 3), N("aend", "ARP END POINT", 1, 32, 16), N("adur", "ARP DURATION", 0, 100, 80), N("ashuf", "ARP SHUFFLE", 0, 100, 50), O("ares", "ARP SHUFFLE RES", ["16TH", "8TH"]), N("avelo", "ARP KEY VELOCITY")]
P += [N("k1", "C1"), N("k2", "C2"), N("padx", "PAD X", 0, 127, 64), N("pady", "PAD Y", 0, 127, 64), N("beam", "BEAM"), N("vol", "VOLUME", 0, 100, 80), N("inp", "INPUT", 0, 100, 50)] + [N("e%d" % i, "PANEL E%d" % i, 0, 127, 64) for i in range(1, 9)]
IX = {p["key"]: i for i, p in enumerate(P)}; assert len(IX) == len(P)
# ---- controls: page, id, type, label, key, shown when (A analog, P pcm, E ext; "" always). Places are in layout/layout.txt
col = lambda i, n, x0=28, x1=1252: int(x0 + (x1 - x0) * (i + .5) / n + .5)
C = []; D = {}
def add(pg, i, t, l, key, *at, w=""): C.append((pg, i, t, l, key, w)); D[pg, i] = at
def row(pg, ks, y, r, x0=28, x1=1252, w=""):
    for n, (k, l) in enumerate(ks): add(pg, k, "knob", l, k, col(n, len(ks), x0, x1) - r, y - r, 2 * r, 2 * r + 52, w=w)
add("HOME", "zone", "step", "", "@zone", 744, 12, 190, 56); add("HOME", "init", "btn", "INIT", "", 946, 12, 130, 56); add("HOME", "panic", "btn", "PANIC", "", 1088, 12, 164, 56)
add("HOME", "prev", "chev", "<", "", 20, 98, 72, 110); add("HOME", "next", "chev", ">", "", 360, 98, 72, 110); add("HOME", "amount", "slider", "AMOUNT", "", 590, 176, 200, 52)
add("HOME", "scope", "step", "", "@scope", 896, 102, 356, 60); add("HOME", "random", "btn1", "RANDOM", "", 896, 174, 200, 56); add("HOME", "undo", "btn", "UNDO", "", 1108, 174, 144, 56)
row("HOME", [("h%d" % i, "") for i in range(1, 9)], 458, 66)
for k, l, x, y, w, t in (("load", "LOAD", 892, 258, 360, "btn1"), ("store", "STORE", 892, 346, 174, "btn"), ("revert", "REVERT", 1078, 346, 174, "btn"), ("import", "IMPORT", 892, 434, 174, "btn"), ("export", "EXPORT", 1078, 434, 174, "btn"), ("name", "NAME", 892, 522, 174, "btn"), ("init2", "INIT", 1078, 522, 174, "btn")): add("PATCHES", k, t, l, "", x, y, w, 72)
add("PATCHES", "bank", "step", "", "@bank", 620, 8, 632, 56); add("PATCHES", "list", "list", "", "", 28, 80, 822, 540)
for o in (1, 2):
    g = "OSC %d" % o; q = "o%d" % o
    add(g, "zone", "step", "", "@zone", 1062, 8, 190, 56); add(g, q + "type", "seg", "", q + "type", 28, 86, 420, 56); add(g, q + "sw", "pill", "OSC %d" % o, q + "sw", 1088, 86, 164, 56)
    add(g, q + "ana", "step", "", q + "ana", 500, 84, 570, 60, w="A"); add(g, q + "pcm", "step", "", q + "pcm", 500, 84, 570, 60, w="P")
    for k, l, x, w in ((q + "vari", "VARIPHRASE", 28, 256), (q + "tempo", "TEMPO SYNC", 300, 256), (q + "robot", "ROBOT", 572, 166)): add(g, k, "pill", l, k, x, 156, w, 56, w="P")
    row(g, [(q + "coarse", "COARSE"), (q + "fine", "FINE"), (q + "pitch", "PITCH"), (q + "level", "LEVEL")], 296, 60, 28, 640, w="APE")
    row(g, [(q + "pw", "PW"), (q + "fat", "FAT"), (q + "detune", "DETUNE"), (q + "impact", "IMPACT")], 296, 60, 640, 1252, w="A"); row(g, [(q + "time", "TIME"), (q + "formant", "FORMNT")], 296, 60, 640, 946, w="P")
    row(g, [(q + "pitlfo", "P.LFO"), (q + "pitenv", "P.ENV")], 500, 60, 28, 334, w="APE"); row(g, [(q + "pwlfo", "W.LFO"), (q + "pwenv", "W.ENV"), (q + "sublvl", "SUB"), (q + "suboct", "SUBOCT")], 500, 60, 334, 946, w="A")
    row(g, [(q + "timelfo", "T.LFO"), (q + "timeenv", "T.ENV"), (q + "frmlfo", "F.LFO"), (q + "frmenv", "F.ENV")], 500, 60, 334, 946, w="P"); row(g, [(q + "rate", "RATE"), (q + "delay", "DELAY")], 500, 60, 946, 1252, w="APE")
add("PITCH", "zone", "step", "", "@zone", 1062, 8, 190, 56)
for o, y in ((1, 0), (2, 276)):
    q = "o%d" % o; row("PITCH", [(q + "pa", "ATTACK"), (q + "pd", "DECAY"), (q + "ps", "SUS"), (q + "pr", "REL")], 184 + y, 66, 380, 960); add("PITCH", q + "lfo", "step", "LFO WAVE", q + "lfo", 1000, 140 + y, 252, 60); add("PITCH", q + "sync", "pill", "KEY SYNC", q + "sync", 1000, 226 + y, 252, 56)
add("MOD", "zone", "step", "", "@zone", 1062, 8, 190, 56); add("MOD", "modsw", "pill", "MOD", "modsw", 28, 118, 140, 60); add("MOD", "modtype", "step", "MODULATOR", "modtype", 190, 118, 330, 60); add("MOD", "struct", "step", "STRUCTURE", "struct", 28, 230, 492, 60)
row("MOD", [("modlvl", "ORIG"), ("modatk", "RING A"), ("modrel", "RING R")], 184, 72, 540, 1252)
add("MOD", "poly", "seg", "", "poly", 28, 336, 240, 56)
for k, l, x, w in (("legato", "LEGATO", 300, 190), ("portasw", "PORTA", 506, 172), ("arpsw", "ARP", 694, 136), ("arphold", "ARP HOLD", 846, 226)): add("MOD", k, "pill", l, k, x, 336, w, 56)
row("MOD", [("oct", "OCTAVE"), ("coarse", "COARSE"), ("fine", "FINE"), ("porta", "PORTA"), ("bendup", "BEND+"), ("benddn", "BEND-")], 490, 66)
for c in (1, 2):
    g = "COSM %d" % c; q = "c%d" % c
    add(g, "zone", "step", "", "@zone", 1062, 8, 190, 56); add(g, q + "sw", "pill", "COSM %d" % c, q + "sw", 28, 86, 186, 60); add(g, q + "type", "step", "", q + "type", 232, 86, 420, 60); add(g, q + "lfo", "step", "", q + "lfo", 760, 86, 230, 60); add(g, q + "sync", "pill", "KEY SYNC", q + "sync", 1010, 88, 242, 56)
    row(g, [(q + "p%d" % i, "") for i in range(1, 9)], 238, 62); row(g, [(q + k, l) for k, l in (("a", "ATTACK"), ("d", "DECAY"), ("s", "SUS"), ("r", "REL"), ("rate", "RATE"), ("delay", "DELAY"))], 484, 62, 334, 1252)
add("AMP", "zone", "step", "", "@zone", 1062, 8, 190, 56); add("AMP", "asw", "pill", "AMP", "asw", 28, 86, 140, 60); add("AMP", "alfo", "step", "", "alfo", 760, 86, 230, 60); add("AMP", "async", "pill", "KEY SYNC", "async", 1010, 88, 242, 56)
row("AMP", [("aa", "ATTACK"), ("ad", "DECAY"), ("as", "SUS"), ("ar", "REL"), ("alevel", "LEVEL"), ("apan", "PAN")], 238, 62, 334, 1252); row("AMP", [("amfx", "MFX"), ("acho", "CHORUS"), ("arev", "REVERB"), ("arate", "RATE"), ("adelay", "DELAY"), ("alfod", "DEPTH")], 484, 62)
for n, (g, l, ks) in enumerate((("m", "MFX", [("mlevel", "LEV"), ("mcho", "CHO"), ("mrev", "REV")] + [("mp%d" % i, "P%d" % i) for i in range(1, 7)]), ("c", "CHORUS", [("clevel", "LEV"), ("crev", "REV")] + [("cp%d" % i, "P%d" % i) for i in range(1, 5)]), ("r", "REVERB", [("rlevel", "LEV"), ("rp1", "TIME"), ("rp2", "DAMP"), ("rp3", "PRE"), ("rp4", "TONE"), ("rp5", "P5")]))):
    y = 84 + n * 182; add("FX", g + "sw", "pill", l, g + "sw", 28, y + 10, 190, 56); add("FX", g + "type", "step", "", g + "type", 28, y + 84, 340, 60)
    for i, (k, l2) in enumerate(ks): add("FX", k, "knob", l2, k, 386 + i * 97, y + 6, 92, 144)
for i in range(1, 9):
    y = 118 + (i - 1) * 63
    for k, x, w in (("src", 78, 260), ("d1", 350, 300), ("s1", 658, 142), ("d2", 812, 300), ("s2", 1120, 132)): add("MATRIX", "x%d%s" % (i, k), "step", "", "x%d%s" % (i, k), x, y, w, 56)
add("ARP", "arpsw", "pill", "ARP", "arpsw", 28, 84, 136, 56); add("ARP", "arphold", "pill", "HOLD", "arphold", 176, 84, 154, 56); add("ARP", "motif", "step", "", "motif", 346, 82, 290, 60); add("ARP", "agrid", "step", "", "agrid", 650, 82, 190, 60); add("ARP", "aend", "step", "", "aend", 854, 82, 190, 60); add("ARP", "alines", "step", "", "@alines", 1058, 82, 194, 60)
add("ARP", "agr", "grid", "", "", 28, 156, 1224, 352)
for k, l, key, x, w in (("brush", "BRUSH", "@brush", 28, 160), ("anote", "LINE NOTE", "@anote", 200, 180), ("aoct", "OCTAVES", "aoct", 392, 150), ("adur", "LENGTH", "adur", 554, 150), ("ashuf", "SHUFFLE", "ashuf", 716, 160), ("ares", "RES", "ares", 888, 150), ("avelo", "VELO", "avelo", 1050, 140)): add("ARP", k, "step", l, key, x, 556, w, 60)
add("ARP", "aclear", "btn", "X", "", 1200, 556, 52, 60)
add("CTRL", "pad", "pad", "", "", 28, 90, 620, 520); row("CTRL", [("k1", "C1"), ("k2", "C2"), ("beam", "BEAM")], 190, 84, 680, 1252); row("CTRL", [("padx", "PAD X"), ("pady", "PAD Y"), ("vol", "VOLUME")], 460, 84, 680, 1252); add("CTRL", "phold", "pill", "HOLD", "@phold", 420, 10, 160, 54)
add("ANALYZER", "hold", "btn", "HOLD", "", 864, 452, 186, 72); add("ANALYZER", "reset", "btn", "RESET", "", 1066, 452, 186, 72); add("ANALYZER", "fft", "step", "", "@fft", 864, 540, 388, 68)
# the Roland panel: what is on it comes from tools/panel.py, which draws it at these places
key = lambda i, x, y, w=92, h=46, l="": add("PANEL", i, "key", l, "", x, y, w, h)
add("PANEL", "inp", "pknob", "INPUT", "inp", 40, 34, 92, 92); add("PANEL", "vol", "pknob", "VOLUME", "vol", 188, 34, 92, 92)
for n, i in enumerate(("vcard", "preview", "keypad")): key(i, 12 + n * 101, 158, 92, 42)
for n in range(12): key(("n%d" % (n + 1)) if n < 10 else ("bankdn", "bankup")[n - 10], 12 + n % 3 * 101, 242 + n // 3 * 64, 92, 33)
add("PANEL", "lcd", "lcd", "", "", 320, 0, 640, 480); add("PANEL", "dial", "dial", "", "", 972, 54, 104, 104)
for n, i in enumerate(("mode", "ctrl", "exit")): key(i, 1090 + n * 63, 40, 54, 44)
for n, i in enumerate(("dec", "up", "inc")): key(i, 1090 + n * 63, 118, 54, 44)
for n, i in enumerate(("left", "down", "right")): key(i, 1090 + n * 63, 196, 54, 44)
key("shift", 978, 196, 92, 44); add("PANEL", "card", "key", "", "", 978, 286, 286, 40); add("PANEL", "lcdc", "dial", "", "", 984, 384, 72, 72); add("PANEL", "power", "key", "", "", 1184, 366, 80, 100)
for i in range(8): add("PANEL", "e%d" % (i + 1), "pknob", "", "e%d" % (i + 1), 34 + i * 156, 512, 100, 100)
add("SETUP", "osfile", "btn1", "CHOOSE THE OS ZIP", "", 852, 90, 400, 72); add("SETUP", "import2", "btn", "IMPORT PRESETS", "", 852, 200, 400, 72)
for i, (k, l) in enumerate((("system", "SYSTEM"), ("buffer", "BUFFER"), ("sync", "TEMPO"), ("bg3d", "3D MODEL"))): add("SETUP", k, "step", l, "@" + k, 28 + i * 311, 352, 291, 60)
# ---- the placement file
LF = J("layout", "layout.txt"); pos, pg = {}, None
if os.path.exists(LF):
    for l in open(LF):
        m = re.match(r"\[(.+)\]", l)
        if m: pg = m.group(1)
        m = re.match(r"(\w+) (-?\d+),(-?\d+),(\d+),(\d+)\s*$", l)
        if m: pos[pg, m.group(1)] = tuple(map(int, m.groups()[1:]))
for k, v in D.items(): pos.setdefault(k, v)
with open(LF, "w") as f:
    f.write("# VXT: where every control sits on its page: id x,y,w,h in page pixels (1280 x 628). Change a line and build again: only that control moves.\n")
    for p in PAGES:
        f.write("\n[%s]\n" % p)
        for (q, i, *_) in C:
            if q == p: f.write("%s %d,%d,%d,%d\n" % ((i,) + tuple(pos[p, i])))
json.dump([[p, i, t, l, *pos[p, i]] for (p, i, t, l, *_) in C if p == "PANEL"], open(J("build", "panel.json"), "w"))
# ---- the MPC side
L = ["# VXT: generated by tools/gen.py. MPC's own part of the pages: invisible knobs under the drawn ones", "label_scale=1.7", "theme_bg=060e04", "theme_panel=060e04", "theme_line=060e04", "theme_ink=ededed", "theme_accent=ff5a1f"]
Q = {}
for p in PAGES:
    ks = [k[4] for k in C if k[0] == p and k[2] in ("knob", "pknob") and (not k[5] or "A" in k[5])]; Q[p] = ks[:16]
Q["PATCHES"] = ["wheel"]; Q["ANALYZER"] = ["vol"]; Q["SETUP"] = ["vol"]; Q["MATRIX"] = ["x%ds1" % i for i in range(1, 9)] + ["x%ds2" % i for i in range(1, 9)]; Q["ARP"] = ["tempo", "adur", "ashuf", "avelo", "aend", "aoct", "agrid", "motif"]; Q["PANEL"] = ["e%d" % i for i in range(1, 9)] + ["inp", "vol"]; Q["FX"] = [k for k in Q["FX"] if k][:16]
L += ["qlinks_track = " + ",".join(Q["HOME"]), ""]; VW = dict(A="Main", P="Pcm", E="Ext")
for p in PAGES:
    L.append("[tab %s]" % p)
    for (q, i, t, l, key, w) in C:
        if q != p: continue
        x, y, wd, h = pos[p, i]
        for v in (w or ("APE" if p[:3] == "OSC" else "A")):
            if t in ("knob", "pknob"): r = wd // 2; L.append('knob cx=%d cy=%d r=%d ns=0 vs=0 bw=%d label="" key=%s when=view:%s' % (x + r, y + r + 86, r, 2 * r, key, VW[v]))
            if t in ("step", "seg", "list", "grid", "dial"): L.append('knob cx=%d cy=%d r=%d ns=0 vs=0 bw=%d label="" key=wheel when=view:%s' % (x + wd // 2, y + h // 2 + 86, min(h // 2 - 2, 240), min(wd, 960), VW[v]))
    L += ['knob cx=500 cy=432 r=250 ns=0 vs=0 bw=960 label="" key=wheel when=view:List', 'qlinks "%s" = %s' % (p, ",".join(Q[p])), ""]
open(J("layout.conf"), "w").write("\n".join(L)); json.dump(dict(params=P), open(J("params.json"), "w"), indent=1)
json.dump(dict(name="VXT", vendor="L'Cronx", uid="LcVX", version=int("%d%02d%02d" % tuple(map(int, VER.split(".")))), so="vxt.so", params="params.json", layout="layout.conf", skin_post="tools/skin_post.py", tile="art/tile.png", programs=dict(param="preset"), targets=["aarch64"],
     defines=dict(SAMPLE_ACCURATE=1, HAS_SONG_POS=1, PARAM_TEXT_MAX=48, MODULE_SUBDIR='"data"')), open(J("vst.json"), "w"), indent=1)
# ---- the plugin side
q = lambda s: json.dumps(s, ensure_ascii=False)
G = ["// Generated by tools/gen.py: do not edit.", "pub const VERSION: &str = %s;" % q(VER), "pub const PAGES: [&str; %d] = %s;" % (len(PAGES), q(PAGES)), "#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[allow(non_camel_case_types, dead_code)] #[repr(usize)] pub enum K { %s }" % ", ".join({"struct": "structure", "as": "asus", "async": "alsync"}.get(p["key"], p["key"]) for p in P),
     "pub const N: usize = %d;" % len(P), "pub struct Prm { pub key: &'static str, pub name: &'static str, pub min: i32, pub max: i32, pub def: i32, pub opts: &'static [&'static str] }", "pub static PRM: [Prm; N] = ["]
for p in P: o = p.get("options"); G.append("  Prm { key: %s, name: %s, min: %d, max: %d, def: %d, opts: &%s }," % (q(p["key"]), q(p["name"]), 0 if o else p["min"], len(o) - 1 if o else p["max"], p["default"], q(o or [])))
TN = dict(knob="Knob", pknob="PKnob", pill="Pill", step="Step", seg="Seg", btn="Btn", btn1="Btn1", chev="Chev", slider="Slider", list="List", grid="Grid", pad="Pad", key="Key", lcd="Lcd", dial="Dial")
G += ["];", "#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum T { %s }" % ", ".join(TN.values()), "/// n: a parameter (>= 0); own: something of the pages' own; when: bits for analog 1, PCM 2, external 4",
      "pub struct Ctl { pub page: usize, pub id: &'static str, pub t: T, pub label: &'static str, pub n: i32, pub own: &'static str, pub when: u8, pub x: i32, pub y: i32, pub w: i32, pub h: i32 }", "pub static CTL: [Ctl; %d] = [" % len(C)]
for (p, i, t, l, key, w) in C:
    own = key[1:] if key.startswith("@") else ""; n = IX[key] if key and not own else -1; wn = sum({"A": 1, "P": 2, "E": 4}[c] for c in w) or 7
    G.append("  Ctl { page: %d, id: %s, t: T::%s, label: %s, n: %d, own: %s, when: %d, x: %d, y: %d, w: %d, h: %d }," % ((PAGES.index(p), q(i), TN[t], q(l), n, q(own), wn) + tuple(pos[p, i])))
open(J("plugin", "src", "gen.rs"), "w").write("\n".join(G) + "\n];\npub static SRC: [&str; %d] = %s;\npub static DST: [&str; %d] = %s;\n" % (len(SRC), q(SRC), len(DST), q(DST)))
print("gen: %d controls, %d parameters" % (len(C), len(P)))
