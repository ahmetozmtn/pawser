"""Mochi'nin özgün vektör çizimlerinden PNG karelerini ve kliplerini üretir."""
import json
import math
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1] / "assets/pets/mochi"
INK, FUR, GOLD = "#40251f", "#ffe7bf", "#f8aa52"
WHITE, PINK, SHADE = "#fffaf1", "#ffa69f", "#d77d39"
MINT = "#8ce0c3"
CLIPS = {
    "idle": [800, 350, 100, 350, 900],
    "walk": [90] * 8,
    "run": [55] * 8,
    "rest": [700, 500, 700],
    "sleep": [850, 450, 850, 450],
    "wake": [65, 85, 100],
    "swat": [80, 80, 80, 80],
    "hold": [140, 140, 140, 140],
    "roll": [80] * 6,
    "dizzy": [80] * 8,
}
ONE_SHOT = {"wake", "swat", "roll", "dizzy"}


def path(d, fill=FUR, width=3.3, stroke=INK):
    return f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>'


def oval(x, y, rx, ry, color, width=0):
    return (f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" '
            f'fill="{color}" stroke="{INK}" stroke-width="{width}"/>')


def group(transform, content):
    return f'<g transform="{transform}">{content}</g>'


def sparkle(cx, cy, r, fill=MINT):
    d = (f"M{cx} {cy-r} Q{cx} {cy} {cx+r} {cy} "
         f"Q{cx} {cy} {cx} {cy+r} "
         f"Q{cx} {cy} {cx-r} {cy} "
         f"Q{cx} {cy} {cx} {cy-r}Z")
    return path(d, fill, 2.2)


def head(right, eyes, ears, happy, dizzy=False, mask_id="mask"):
    # Yüz hafifçe izleyiciye dönük. Benek anatomik sol kulakta kalır.
    shape = ("M-30 -8 Q-35 -21 -27 -36 Q-23 -41 -10 -25 "
             "Q-5 -27 0 -26 Q-4 -34 4 -30 L9 -25 "
             "Q27 -40 31 -34 Q36 -26 30 -8 "
             "Q40 -2 32 1 Q42 8 31 10 Q36 17 24 16 "
             "C13 28 -17 28 -28 15 Q-41 15 -34 8 Q-44 4 -34 0 Q-40 -6 -30 -8Z")
    patch = ("M6 -26 Q-3 -24 1 -19 Q-9 -14 3 -12 "
             "C10 4 22 -2 38 6 L40 -44 L6 -44Z")
    face = f'<clipPath id="{mask_id}"><path d="{shape}"/></clipPath>'
    face += path(shape, FUR, 0)
    face += f'<g clip-path="url(#{mask_id})">' + group(
        "scale(-1 1)" if right else "", path(patch, GOLD, 0)) + "</g>"
    face += path(shape, "none")
    face += path("M-28 -15 Q-30 -34 -25 -32 L-16 -23 Q-24 -21 -28 -15"
                 " M18 -21 Q30 -35 29 -27 L27 -14 Q23 -19 18 -21", PINK, 0)
    for x in (-18, 7):
        face += oval(x - 5 if x < 0 else x + 6, 8, 5, 2.4, PINK)
        if dizzy:
            # Küçük boyutta da okunan sade dönen göz spirali.
            face += path(
                f"M{x-4.5} -3.5 C{x-4.5} -7.5 {x+5.5} -7.5 {x+5.5} 0 "
                f"C{x+5.5} 6.5 {x-5.5} 6.5 {x-5.5} 1 C{x-5.5} -3 {x+2.2} -3 {x+2.2} 1 "
                f"C{x+2.2} 3 {x-1} 3 {x-1} 0",
                "none", 2.6,
            )
        elif eyes == 0:
            face += path(f"M{x-5} 0 q4 6 10 0", "none", 2.9)
        elif eyes < 0:
            # Mutlu kapalı kavis (yuvarlanma).
            face += path(f"M{x-5} 2 q5 -7 10 0", "none", 2.9)
        else:
            face += oval(x, 0, 4.4, 6.5 * eyes, INK)
            if eyes > .6:
                face += oval(x + 1, -2.5, 1.6, 1.7, WHITE)
    face += oval(-6, 4, 2, 1.3, INK)
    if dizzy:
        face += path("M-12 9 Q-9 6 -6 9 Q-3 12 0 9", "none", 2.0)
    else:
        if happy:
            face += path("M-10 8 Q-7 20 -3 8Z", "#ef8278", 1.7)
        face += path("M-12 7 Q-10 10 -6 7 Q-3 10 0 7", "none", 1.9)
    return group(f"scale(1 {ears})", face)


def tail(angle):
    curve = "M89 80 C119 75 122 23 98 26 Q90 27 90 34"
    layers = path(curve, "none", 24) + path(curve, "none", 17.4, GOLD)
    layers += path("M105 67 Q102 61 117 60 L118 51 Q109 49 104 54Z", SHADE, 0)
    layers += path("M111 31 Q106 25 98 26 Q90 27 90 34", "none", 17.4, "#fff1d4")
    return group(f"rotate({angle} 89 80)", layers)


def paw(x, y, dx, lift, far):
    foot = f"M{x} {y} Q{x+dx*.4} {102-lift} {x+dx} {110-lift}"
    return (path(foot, "none", 17) + path(foot, "none", 10.5, "#efc992" if far else FUR)
            + oval(x+dx, 110-lift, 5.3, 5.3, "#f5dfc6" if far else WHITE))


def raised_paw(sx, sy, ex, ey, show_pads=True):
    """Pati atma ve tutunma için öne uzanan ön pati."""
    mx, my = (sx + ex) * 0.5, (sy + ey) * 0.5 + 3
    arm = f"M{sx:.1f} {sy:.1f} Q{mx:.1f} {my:.1f} {ex:.1f} {ey:.1f}"
    out = path(arm, "none", 17.5) + path(arm, "none", 11.2, FUR)
    out += oval(ex, ey, 8.6, 7.2, WHITE, 3.1)
    if show_pads:
        out += oval(ex, ey + 1.4, 3.1, 2.3, PINK)
        out += oval(ex - 3.6, ey - 1.8, 1.5, 1.5, PINK)
        out += oval(ex, ey - 3.0, 1.5, 1.5, PINK)
        out += oval(ex + 3.6, ey - 1.6, 1.5, 1.5, PINK)
    return out


def draw_swat(i, right):
    # Konsept görseldeki pati atma pozuna uyumlu 4 karelik tek seferlik vuruş.
    sway = [0.0, 1.0, 0.7, 0.15][i]
    paw_pos = [(28, 92), (19, 58), (17, 64), (27, 94)][i]
    layers = tail(-11 + 4 * sway)
    # Arka bacaklar ve destek ön bacak.
    layers += paw(88, 92, 4, 0, True)
    layers += paw(53, 92, -3, 0, True)
    layers += oval(74, 88 - sway * 2, 36, 22, FUR, 3.4)
    layers += paw(93, 93, 2, 0, False)
    layers += oval(94, 91 - sway, 10, 7.5, FUR)
    # Kafa hafif geriye yaslanır, gülümser.
    layers += group(f"translate({50 - sway*2:.1f} {67 - sway*2:.1f}) rotate({-4 + sway*7:.1f})",
                    head(right, 1, 1.0, True))
    # Öne kalkmış pembe yastıklı pati.
    layers += raised_paw(48, 86, paw_pos[0], paw_pos[1], show_pads=(i in (1, 2)))
    if i == 1:
        layers += sparkle(17, 36, 7.5, MINT)
    elif i == 2:
        layers += sparkle(15, 41, 5.5, MINT)
    return layers


def draw_hold(i, right):
    # Sürüklemede iki ön patiyle öne tutunan, kilitli odaklı poz.
    phase = math.tau * i / 4
    sway = math.sin(phase)
    bob = 1.6 * sway
    y = 87 + bob
    layers = tail(-12 + 4 * sway)
    # Uzak arka bacak + uzak öne uzanan tutunma patisi.
    layers += paw(90, y + 4, 7, 2, True)
    layers += raised_paw(50, y + 2, 23, 97 + bob * 0.5, show_pads=False)
    layers += oval(74, y, 36, 22, FUR, 3.4)
    layers += paw(95, y + 5, 4, 0, False)
    layers += oval(95, y + 2, 9.5, 7.5, FUR)
    # Kafa öne eğilir, iki pati önde kenetlenmiş görünür.
    layers += group(f"translate(48 {y - 19:.1f}) rotate({8 + 2*sway:.1f})",
                    head(right, 1, 1.04, False))
    layers += raised_paw(53, y + 6, 20, 104 + bob * 0.5, show_pads=False)
    return layers


def draw_roll(i, right):
    # 6 karelik 360 derece yuvarlanma topu; tuval kenarlarından güvenli içeride kalır.
    angle = -60 * i
    cx, cy = 64, 72
    ball = ""
    # Kıvrılmış krem gövde ve dış halkayı saran çizgili kuyruk.
    ball += oval(cx + 4, cy + 4, 33, 30, FUR, 3.4)
    ball += path(
        f"M{cx+28} {cy-12} C{cx+45} {cy+4} {cx+32} {cy+36} {cx+2} {cy+34} "
        f"C{cx-18} {cy+33} {cx-24} {cy+16} {cx-10} {cy+12} "
        f"C{cx+4} {cy+8} {cx+16} {cy+16} {cx+22} {cy+2}Z",
        GOLD, 3.2,
    )
    ball += path(
        f"M{cx+25} {cy+6} Q{cx+31} {cy+16} {cx+21} {cy+24} L{cx+14} {cy+20} Q{cx+22} {cy+13} {cx+18} {cy+5}Z",
        SHADE, 0,
    )
    ball += path(
        f"M{cx-2} {cy+14} Q{cx-10} {cy+18} {cx-4} {cy+26} L{cx-13} {cy+27} "
        f"C{cx-22} {cy+24} {cx-21} {cy+14} {cx-8} {cy+12}Z",
        "#fff1d4", 0,
    )
    # Sıkıca içeri çekilmiş küçük beyaz patiler.
    ball += oval(cx - 12, cy + 20, 8.5, 6.2, WHITE, 3.0)
    ball += oval(cx + 4, cy + 22, 8.5, 6.2, WHITE, 3.0)
    # Topun üst-solunda mutlu kapalı gözlü kafa (yön tutarlı benek).
    ball += group(f"translate({cx-11} {cy-10}) scale(0.76) rotate(-12)",
                  head(right, -1, 0.92, True, mask_id="rollmask"))
    return group(f"rotate({angle} {cx} {cy})", ball)


def draw_dizzy(i, right):
    # Hızlı yön değişimi sonrası baş sallama, dönen gözler ve sakin yörünge yıldızları.
    phase = math.tau * i / 8
    wobble = math.sin(phase)
    layers = tail(-12 + 4 * wobble)
    layers += oval(72, 92, 36, 23, FUR, 3.4)
    layers += oval(32, 111, 12, 6, WHITE, 3)
    layers += oval(51, 111, 12, 6, WHITE, 3)
    layers += group(f"translate({46 + 2.5*wobble:.1f} 80) rotate({9*wobble:.1f})",
                    head(right, 1, 0.90, False, dizzy=True))
    # Baş üstünde sakin iki altın yıldız (parlak flaş yok, y >= 11).
    for offset, r in ((0.0, 6.2), (math.pi, 4.8)):
        a = phase + offset
        sx = 47 + 20 * math.cos(a)
        sy = 24 + 6.5 * math.sin(a)
        layers += sparkle(sx, sy, r, GOLD)
    return layers


def draw(clip, i, right):
    if clip == "swat":
        layers = draw_swat(i, right)
    elif clip == "hold":
        layers = draw_hold(i, right)
    elif clip == "roll":
        layers = draw_roll(i, right)
    elif clip == "dizzy":
        layers = draw_dizzy(i, right)
    else:
        phase = math.tau * i / len(CLIPS[clip])
        moving = clip in ("walk", "run")
        run = clip == "run"
        asleep = clip == "sleep" or (clip == "wake" and i == 0)
        low = asleep or clip == "rest" or (clip == "wake" and i == 1)
        sway = math.sin(phase)
        bob = (5 if run else 2) * sway**2 if moving else sway
        y = 92 if low else 82 - bob
        x = 44 if run else 45
        layers = ""
        if not asleep:
            layers += tail((-10 if low else -6) + (5 if run else 3) * sway)
        legs = ["", ""]
        if not low:
            for near in (0, 1):
                for front in (0, 1):
                    base = (49 if front else 91) + (4 if near else -4)
                    step = phase + math.pi * (near + front)
                    if run:
                        step = phase + math.pi * front + (1-near)*.65
                    dx = (17 if run else 10) * math.cos(step) if moving else (near*2-1)*5
                    lift = max(0, math.sin(step)) * (12 if run else 8) if moving else 0
                    legs[near] += paw(base, y+5, dx, lift, not near)
        layers += legs[0]
        layers += oval(72, y, 40 if run else 36, 23 if low else 24, FUR, 3.4)
        layers += legs[1]
        if not low:
            # Arka bacağın üst konturunu gövdeyle birleştir.
            layers += oval(95, y+3, 10, 8, FUR)
        if low:
            layers += oval(32, 111, 12, 6, WHITE, 3)
            layers += oval(51, 111, 12, 6, WHITE, 3)
        eyes = 0 if asleep or (clip == "idle" and i == 2) else 1
        if clip == "rest" or (clip == "wake" and i == 1):
            eyes = .35
        if clip == "wake" and i == 1:
            eyes = .75
        hy = 91 - sway if asleep else 80 if low else y - 18
        tilt = -10 if asleep else 6 if run else 3
        layers += group(f"translate({x} {hy}) rotate({tilt})",
                        head(right, eyes, .82 if asleep else 1, moving))
        if asleep:
            layers += path("M100 86 C119 90 115 116 90 117 L56 117 "
                           "C31 117 31 98 49 95 C67 91 81 103 88 91Z", GOLD)
            layers += path("M93 95 Q100 105 92 115 L84 115 Q91 104 85 96Z", SHADE, 0)
            layers += path("M62 96 Q55 101 63 105 Q68 109 60 115 L53 115 "
                           "C34 115 33 98 50 96Z", "#fff1d4", 0)
    if right:
        layers = group("translate(128 0) scale(-1 1)", layers)
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" '
            'stroke-linecap="round" stroke-linejoin="round">' + layers + '</svg>')


def main():
    clips = {}
    for name, durations in CLIPS.items():
        frames = []
        for i, duration in enumerate(durations):
            frame = {"duration_ms": duration}
            for direction in ("left", "right"):
                file = f"{name}-{i}-{direction}.png"
                subprocess.run(["rsvg-convert", "-o", ROOT / file], check=True,
                               input=draw(name, i, direction == "right").encode())
                frame[direction] = file
            frames.append(frame)
        clips[name] = {
            "loop": name not in ONE_SHOT,
            "anchor": [64, 118],
            "frames": frames,
        }
    (ROOT / "pet.json").write_text(json.dumps({"clips": clips}, indent=2) + "\n")


if __name__ == "__main__":
    main()
