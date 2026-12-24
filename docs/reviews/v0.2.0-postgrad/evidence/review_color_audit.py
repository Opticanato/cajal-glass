#!/usr/bin/env python3
"""THROWAWAY reviewer audit: WCAG 2.x contrast, CVD simulation (Machado 2009, severity 1.0),
CIEDE2000 separations, and contrast_ink() rule vs WCAG optimum. Pure Python."""
import math, itertools

def lin(c):
    c /= 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

def delin(v):
    v = min(max(v, 0.0), 1.0)
    return 255.0 * (12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055)

def L(rgb):
    r, g, b = (lin(x) for x in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b

def cr(a, b):
    la, lb = L(a), L(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)

def over(fg, a, bg):  # alpha-composite (sRGB space, as egui does for unmultiplied colors ~ approx)
    t = a / 255.0
    return tuple(fg[i] * t + bg[i] * (1 - t) for i in range(3))

# --- tokens copied from src/lib.rs ---
CH = {1: ("Cyan", (0, 229, 255)), 2: ("Pink", (255, 107, 187)), 3: ("Lime", (57, 255, 20)),
      4: ("Purple", (124, 77, 255)), 5: ("Amber", (255, 179, 0)), 6: ("White", (245, 245, 245)),
      7: ("Black", (18, 20, 26))}
D = dict(canvas=(8, 9, 12), pod=(12, 14, 20), card=(14, 17, 24), text=(238, 242, 248), muted=(156, 166, 184),
         chip_idle=(24, 27, 34), chip_border=(46, 51, 63), dis_bg=(18, 20, 26), dis_txt=(125, 132, 145),
         key_bg=(24, 28, 38), hint=(150, 155, 170), track=(50, 52, 60), icon_dis=(95, 102, 118))
Lt = dict(canvas=(242, 239, 233), pod=(252, 247, 246), card=(252, 248, 246), text=(24, 26, 32), muted=(92, 98, 112),
          chip_idle=(240, 236, 235), chip_border=(204, 199, 198), dis_bg=(245, 241, 240), dis_txt=(135, 140, 152),
          key_bg=(236, 232, 230), hint=(60, 65, 80), track=(56, 58, 66), icon_dis=(155, 160, 170))

def ui_accent(ch, light):
    raw = CH[ch][1]
    if not light and ch == 7: return (226, 232, 240)
    if light and ch == 6: return (24, 26, 32)
    return raw

def contrast_ink(c):
    luma = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
    return (16, 18, 24) if luma > 140 else (248, 250, 252)

print("== 1. Text contrast of fixed tokens (WCAG AA: 4.5 normal text, 3.0 large/UI) ==")
for name, T in (("Dark Void", D), ("Light Archival", Lt)):
    print(f"[{name}]")
    print(f"  text_fg on canvas            {cr(T['text'], T['canvas']):5.2f}")
    print(f"  muted_fg on card_bg          {cr(T['muted'], T['card']):5.2f}")
    print(f"  empty-canvas hint on canvas  {cr(T['hint'], T['canvas']):5.2f}")
    print(f"  disabled pill text on dis_bg {cr(T['dis_txt'], T['dis_bg']):5.2f}")
    print(f"  disabled icon glyph on dis_bg{cr(T['icon_dis'], T['dis_bg']):5.2f}")
    print(f"  idle chip border vs chip bg  {cr(T['chip_border'], T['chip_idle']):5.2f}  (non-text, 3:1)")
    print(f"  slider track vs pod bg       {cr(T['track'], T['pod']):5.2f}  (non-text, 3:1)")
    idle_ink = over((226, 232, 240), 118, T['canvas']) if name == "Dark Void" else over((24, 26, 32), 130, T['canvas'])
    print(f"  idle window ctrl glyph       {cr(idle_ink, T['canvas']):5.2f}  (non-text, 3:1)")

print("\n== 2. Accent-dependent pairs per channel ==")
hdr = "ch      | dark: key-label/keybg  podrim/canvas  ink-on-fill | light: key-label/keybg  podrim/canvas  hyperlink/canvas  ink-on-fill"
print(hdr)
for ch in range(1, 8):
    row = [f"{ch} {CH[ch][0]:6s}"]
    for light, T in ((False, D), (True, Lt)):
        a = ui_accent(ch, light)
        key = cr(a, T['key_bg'])
        rim = cr(over(a, 110 if light else 155, T['pod']), T['canvas'])
        ink = cr(contrast_ink(a), a)
        if light:
            row.append(f"| {key:5.2f}  {rim:5.2f}  {cr(a, T['canvas']):5.2f}  {ink:5.2f}")
        else:
            row.append(f"| {key:5.2f}  {rim:5.2f}  {ink:5.2f}")
    print("  ".join(row))

print("\n== 3. Stock egui pressed Button under apply_cajal_visuals (text_fg forced by override_text_color) ==")
for ch in range(1, 6):
    a = CH[ch][1]
    fill_d = over(a, 235, D['pod'])
    fill_l = over(a, 220, Lt['pod'])
    print(f"  {CH[ch][0]:6s} dark: text_fg on active fill {cr(D['text'], fill_d):5.2f} (contrast_ink would give {cr(contrast_ink(a), fill_d):5.2f}) | light: {cr(Lt['text'], fill_l):5.2f}")

print("\n== 4. contrast_ink() (Rec.601 luma>140) vs WCAG-optimal choice, sRGB grid step 5 ==")
dark, light = (16, 18, 24), (248, 250, 252)
n = wrong = below45 = below45_opt = 0
worst = (99, None)
for r in range(0, 256, 5):
    for g in range(0, 256, 5):
        for b in range(0, 256, 5):
            c = (r, g, b); n += 1
            ink = contrast_ink(c)
            got = cr(ink, c); best = max(cr(dark, c), cr(light, c))
            if got + 1e-9 < best: wrong += 1
            if got < 4.5: below45 += 1
            if best < 4.5: below45_opt += 1
            if got < worst[0]: worst = (got, c)
print(f"  colors={n}  rule picks the lower-contrast ink: {wrong} ({100*wrong/n:.1f}%)")
print(f"  rule result < 4.5:1: {below45} ({100*below45/n:.1f}%)  | with WCAG-optimal choice: {below45_opt} ({100*below45_opt/n:.1f}%)")
print(f"  worst rule contrast {worst[0]:.2f} at rgb{worst[1]} (optimal there: {max(cr(dark, worst[1]), cr(light, worst[1])):.2f})")

# --- CIELAB / CIEDE2000 ---
def lab(rgb):
    r, g, b = (lin(x) for x in rgb)
    X = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b
    Y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b
    Z = 0.0193339 * r + 0.1191920 * g + 0.9503041 * b
    Xn, Yn, Zn = 0.95047, 1.0, 1.08883
    f = lambda t: t ** (1 / 3) if t > (6 / 29) ** 3 else t / (3 * (6 / 29) ** 2) + 4 / 29
    fx, fy, fz = f(X / Xn), f(Y / Yn), f(Z / Zn)
    return (116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz))

def de2000(l1, l2):
    L1, a1, b1 = l1; L2, a2, b2 = l2
    C1, C2 = math.hypot(a1, b1), math.hypot(a2, b2)
    Cb = (C1 + C2) / 2
    G = 0.5 * (1 - math.sqrt(Cb ** 7 / (Cb ** 7 + 25 ** 7)))
    a1p, a2p = (1 + G) * a1, (1 + G) * a2
    C1p, C2p = math.hypot(a1p, b1), math.hypot(a2p, b2)
    h1p = math.degrees(math.atan2(b1, a1p)) % 360
    h2p = math.degrees(math.atan2(b2, a2p)) % 360
    dLp = L2 - L1; dCp = C2p - C1p
    if C1p * C2p == 0: dhp = 0
    elif abs(h2p - h1p) <= 180: dhp = h2p - h1p
    elif h2p - h1p > 180: dhp = h2p - h1p - 360
    else: dhp = h2p - h1p + 360
    dHp = 2 * math.sqrt(C1p * C2p) * math.sin(math.radians(dhp / 2))
    Lbp = (L1 + L2) / 2; Cbp = (C1p + C2p) / 2
    if C1p * C2p == 0: hbp = h1p + h2p
    elif abs(h1p - h2p) <= 180: hbp = (h1p + h2p) / 2
    elif h1p + h2p < 360: hbp = (h1p + h2p + 360) / 2
    else: hbp = (h1p + h2p - 360) / 2
    T = 1 - 0.17 * math.cos(math.radians(hbp - 30)) + 0.24 * math.cos(math.radians(2 * hbp)) \
        + 0.32 * math.cos(math.radians(3 * hbp + 6)) - 0.20 * math.cos(math.radians(4 * hbp - 63))
    dth = 30 * math.exp(-(((hbp - 275) / 25) ** 2))
    RC = 2 * math.sqrt(Cbp ** 7 / (Cbp ** 7 + 25 ** 7))
    SL = 1 + 0.015 * (Lbp - 50) ** 2 / math.sqrt(20 + (Lbp - 50) ** 2)
    SC = 1 + 0.045 * Cbp; SH = 1 + 0.015 * Cbp * T
    RT = -math.sin(math.radians(2 * dth)) * RC
    return math.sqrt((dLp / SL) ** 2 + (dCp / SC) ** 2 + (dHp / SH) ** 2 + RT * (dCp / SC) * (dHp / SH))

# Sharma et al. (2005) reference pair #1 -> 2.0425
assert abs(de2000((50, 2.6772, -79.7751), (50, 0, -82.7485)) - 2.0425) < 1e-3

MACH = {  # Machado, Oliveira & Fernandes 2009, severity 1.0 (linear RGB)
    "protan": [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    "deutan": [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
    "tritan": [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
}

def sim(rgb, m):
    v = [lin(x) for x in rgb]
    o = [sum(m[i][j] * v[j] for j in range(3)) for i in range(3)]
    return tuple(delin(x) for x in o)

print("\n== 5. Categorical palette: lightness and CVD separability (CIEDE2000) ==")
cats = [CH[i] for i in range(1, 6)]
print("  L* (CIELAB): " + ", ".join(f"{n}={lab(c)[0]:.1f}" for n, c in cats))
for cond in ("normal", "protan", "deutan", "tritan"):
    pairs = []
    for (n1, c1), (n2, c2) in itertools.combinations(cats, 2):
        s1, s2 = (c1, c2) if cond == "normal" else (sim(c1, MACH[cond]), sim(c2, MACH[cond]))
        pairs.append((de2000(lab(s1), lab(s2)), n1, n2))
    pairs.sort()
    print(f"  {cond:7s} min dE00 pairs: " + "; ".join(f"{a}-{b}={d:.1f}" for d, a, b in pairs[:3]))
print("  (dE00 < ~10 is hard to tell apart for small marks / thin strokes; < ~20 is weak for categorical coding)")
