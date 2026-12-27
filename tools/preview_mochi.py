"""T02 için iki yönü üç boyutta ve üç zeminde karşılaştır."""
import json
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
PET = ROOT / "assets/pets/mochi"
OUT = ROOT / "target/mochi"


def panel(frame):
    canvas = Image.new("RGB", (384, 192), "#fffaf4")
    draw = ImageDraw.Draw(canvas)
    draw.rectangle((0, 64, 383, 127), "#192136")
    for y in range(128, 192, 8):
        for x in range(0, 384, 8):
            draw.rectangle((x, y, x+7, y+7), ("#79a9ba", "#f8d697")[(x//8 + y//8) % 2])
    for side, direction in enumerate(("left", "right")):
        with Image.open(PET / frame[direction]) as source:
            for col, size in enumerate((32, 48, 64)):
                sprite = source.resize((size, size), Image.Resampling.LANCZOS)
                for row in range(3):
                    canvas.paste(sprite, (side*192 + col*64 + (64-size)//2, row*64 + 64-size), sprite)
    return canvas


def main():
    OUT.mkdir(exist_ok=True, parents=True)
    clips = json.loads((PET / "pet.json").read_text())["clips"]
    sheet = Image.new("RGB", (768, 192*((len(clips)+1)//2)))
    for index, (name, clip) in enumerate(clips.items()):
        frames = [panel(frame) for frame in clip["frames"]]
        durations = [frame["duration_ms"] for frame in clip["frames"]]
        frames[0].save(OUT / f"{name}.webp", save_all=True, append_images=frames[1:],
                       duration=durations, loop=0 if clip["loop"] else 1, lossless=True)
        sheet.paste(frames[1], (index%2*384, index//2*192))
    sheet.save(OUT / "poses.png")


if __name__ == "__main__":
    main()
