//! M1 clip definitions. The caller supplies the bytes, independently of storage.
mod placement;
pub use placement::OutputBounds;
mod player;
pub use player::{Player, Pose};

use serde::Deserialize;
use std::{collections::BTreeMap, io::Cursor, num::NonZeroU32};

pub const SIZE: usize = 128;
const REQUIRED: [&str; 10] = [
    "idle", "walk", "run", "rest", "sleep", "wake", "swat", "hold", "roll", "dizzy",
];
const ONE_SHOT: [&str; 4] = ["wake", "swat", "roll", "dizzy"];

#[derive(Debug, Deserialize)]
pub struct Pet {
    pub clips: BTreeMap<String, Clip>,
}

#[derive(Debug, Deserialize)]
pub struct Clip {
    #[serde(rename = "loop")]
    pub looping: bool,
    pub anchor: [u16; 2],
    pub frames: Vec<Frame>,
}

#[derive(Debug, Deserialize)]
pub struct Frame {
    pub duration_ms: NonZeroU32,
    pub left: String,
    pub right: String,
}

#[derive(Debug, PartialEq)]
pub enum AssetError {
    Manifest,
    Missing(String),
    Invalid(String),
}

pub fn load_m1(manifest: &[u8], read: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Pet, AssetError> {
    load_with_pixels(manifest, read, |_, _| {})
}

/// Forwards decoded straight-alpha RGBA pixels during loading, never during playback.
/// Discard any staged frames if validation of the full package fails.
pub fn load_with_pixels(
    manifest: &[u8],
    read: impl Fn(&str) -> Option<Vec<u8>>,
    mut store: impl FnMut(&str, &[u8]),
) -> Result<Pet, AssetError> {
    let pet: Pet = serde_json::from_slice(manifest).map_err(|_| AssetError::Manifest)?;
    if pet.clips.len() != REQUIRED.len() {
        return Err(AssetError::Manifest);
    }
    let mut pixels = vec![0; SIZE * SIZE * 4];
    for name in REQUIRED {
        let clip = pet.clips.get(name).ok_or(AssetError::Manifest)?;
        if clip.frames.is_empty()
            || clip.looping != !ONE_SHOT.contains(&name)
            || clip.anchor.iter().any(|&v| usize::from(v) >= SIZE)
        {
            return Err(AssetError::Manifest);
        }
        for frame in &clip.frames {
            for file in [&frame.left, &frame.right] {
                let Some(stem) = file.strip_suffix(".png") else {
                    return Err(AssetError::Manifest);
                };
                if stem.is_empty() || !stem.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
                {
                    return Err(AssetError::Manifest);
                }
                let bytes = read(file).ok_or_else(|| AssetError::Missing(file.clone()))?;
                if !valid_frame(&bytes, &mut pixels) {
                    return Err(AssetError::Invalid(file.clone()));
                }
                store(file, &pixels);
            }
        }
    }
    Ok(pet)
}

fn valid_frame(bytes: &[u8], pixels: &mut [u8]) -> bool {
    let Ok(mut reader) = png::Decoder::new(Cursor::new(bytes)).read_info() else {
        return false;
    };
    let info = reader.info();
    if info.size() != (SIZE as u32, SIZE as u32)
        || info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
        || info.animation_control.is_some()
    {
        return false;
    }
    if reader.next_frame(pixels).is_err() || reader.finish().is_err() {
        return false;
    }
    let mut visible = false;
    for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            let (x, y) = (i % SIZE, i / SIZE);
            if x == 0 || x == SIZE - 1 || y == 0 || y == SIZE - 1 {
                return false;
            }
            visible = true;
        }
    }
    visible
}

#[cfg(test)]
mod tests {
    use super::*;
    const MANIFEST: &[u8] = include_bytes!("../../../assets/pets/mochi/pet.json");
    fn read(file: &str) -> Option<Vec<u8>> {
        std::fs::read(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/pets/mochi/").to_owned() + file,
        )
        .ok()
    }

    #[test]
    fn mochi_frames_have_transparent_margins_and_a_shared_baseline() {
        let pet = load_m1(MANIFEST, read).unwrap();
        assert!(pet.clips.values().all(|c| c.anchor == [64, 118]));
        for (clip, expected_ms) in [("wake", 250), ("swat", 320), ("roll", 480), ("dizzy", 640)] {
            assert_eq!(
                pet.clips[clip]
                    .frames
                    .iter()
                    .map(|f| f.duration_ms.get())
                    .sum::<u32>(),
                expected_ms,
                "duration mismatch for {clip}"
            );
        }
    }

    #[test]
    fn names_missing_and_truncated_frames() {
        let file = "idle-0-left.png";
        assert_eq!(
            load_m1(MANIFEST, |_| None).unwrap_err(),
            AssetError::Missing(file.into())
        );
        let mut bytes = read(file).unwrap();
        bytes.truncate(bytes.len() - 12);
        assert_eq!(
            load_m1(MANIFEST, |_| Some(bytes.clone())).unwrap_err(),
            AssetError::Invalid(file.into())
        );
        // Also verify missing M2 reaction frames report the exact filename.
        assert_eq!(
            load_m1(MANIFEST, |name| (name != "swat-1-right.png")
                .then(|| read(name))
                .flatten())
            .unwrap_err(),
            AssetError::Missing("swat-1-right.png".into())
        );
    }

    #[test]
    fn rejects_invalid_clips_before_reading_files() {
        for (key, value) in [
            ("duration_ms", serde_json::json!(0)),
            ("left", serde_json::json!("../other.png")),
        ] {
            let mut data: serde_json::Value = serde_json::from_slice(MANIFEST).unwrap();
            data["clips"]["idle"]["frames"][0][key] = value;
            assert_eq!(
                load_m1(data.to_string().as_bytes(), |_| panic!()).unwrap_err(),
                AssetError::Manifest
            );
        }
    }
}
