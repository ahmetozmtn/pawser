"""Mochi'nin özgün vektör çizimlerinden PNG karelerini ve kliplerini üretir."""
import json
import math
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1] / "assets/pets/mochi"
INK, FUR, GOLD = "#40251f", "#ffe7bf", "#f8aa52"
WHITE, PINK, SHADE = "#fffaf1", "#ffa69f", "#d77d39"
CLIPS = {
    "idle": [800, 350, 100, 350, 900],
    "walk": [90] * 8,
    "run": [55] * 8,
    "rest": [700, 500, 700],
    "sleep": [850, 450, 850, 450],
    "wake": [65, 85, 100],
}


def path(d, fill=FUR, width=3.3, stroke=INK):
    return f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>'


def oval(x, y, rx, ry, color, width=0):
    return (f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" '
            f'fill="{color}" stroke="{INK}" stroke-width="{width}"/>')


def group(transform, content):
    return f'<g transform="{transform}">{content}</g>'


def head(right, eyes, ears, happy):
    # Yüz hafifçe izleyiciye dönük. Benek anatomik sol kulakta kalır.
    shape = ("M-30 -8 Q-35 -21 -27 -36 Q-23 -41 -10 -25 "
             "Q-5 -27 0 -26 Q-4 -34 4 -30 L9 -25 "
             "Q27 -40 31 -34 Q36 -26 30 -8 "
             "Q40 -2 32 1 Q42 8 31 10 Q36 17 24 16 "
             "C13 28 -17 28 -28 15 Q-41 15 -34 8 Q-44 4 -34 0 Q-40 -6 -30 -8Z")
    patch = ("M6 -26 Q-3 -24 1 -19 Q-9 -14 3 -12 "
             "C10 4 22 -2 38 6 L40 -44 L6 -44Z")
    face = f'<clipPath id="mask"><path d="{shape}"/></clipPath>'
    face += path(shape, FUR, 0)
    face += '<g clip-path="url(#mask)">' + group(
        "scale(-1 1)" if right else "", path(patch, GOLD, 0)) + "</g>"
    face += path(shape, "none")
    face += path("M-28 -15 Q-30 -34 -25 -32 L-16 -23 Q-24 -21 -28 -15"
                 " M18 -21 Q30 -35 29 -27 L27 -14 Q23 -19 18 -21", PINK, 0)
    for x in (-18, 7):
        face += oval(x - 5 if x < 0 else x + 6, 8, 5, 2.4, PINK)
        if eyes == 0:
            face += path(f"M{x-5} 0 q4 6 10 0", "none", 2.9)
        else:
            face += oval(x, 0, 4.4, 6.5 * eyes, INK)
            if eyes > .6:
                face += oval(x + 1, -2.5, 1.6, 1.7, WHITE)
    face += oval(-6, 4, 2, 1.3, INK)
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


def draw(clip, i, right):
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
        clips[name] = {"loop": name != "wake", "anchor": [64, 118], "frames": frames}
    (ROOT / "pet.json").write_text(json.dumps({"clips": clips}, indent=2) + "\n")


if __name__ == "__main__":
    main()
