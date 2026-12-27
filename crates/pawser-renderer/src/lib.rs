//! CPU renderer for an independent off-screen surface.
use pawser_animation::{AssetError, Pet, Pose, SIZE, load_with_pixels};
use std::collections::HashMap;
use tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};

pub struct Sprites(HashMap<String, Pixmap>);

impl Sprites {
    pub fn load(
        manifest: &[u8],
        read: impl Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<(Pet, Self), AssetError> {
        let mut cache = HashMap::new();
        let pet = load_with_pixels(manifest, read, |name, rgba| {
            let mut sprite = Pixmap::new(SIZE as u32, SIZE as u32).unwrap();
            for (dst, &[r, g, b, a]) in sprite.pixels_mut().iter_mut().zip(rgba.as_chunks::<4>().0)
            {
                *dst = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
            }
            cache.insert(name.to_owned(), sprite);
        })?;
        Ok((pet, Self(cache)))
    }

    /// Redraw a dedicated transparent layer. Hidden and missing frames clear stale pixels.
    pub fn draw(&self, layer: &mut Pixmap, pose: Option<Pose<'_>>, size: u32) {
        layer.fill(Color::TRANSPARENT);
        let Some(pose) = pose else { return };
        let origin = pose.top_left(size);
        self.blit(layer, pose.file, size, origin.x as f32, origin.y as f32);
    }

    /// Draw just the sprite when the compositor positions the entire surface.
    pub fn draw_sprite(&self, layer: &mut Pixmap, file: &str) {
        layer.fill(Color::TRANSPARENT);
        self.blit(layer, file, layer.width(), 0., 0.);
    }

    fn blit(&self, layer: &mut Pixmap, file: &str, size: u32, x: f32, y: f32) {
        let Some(image) = self.0.get(file) else {
            return;
        };
        let scale = size as f32 / SIZE as f32;
        let transform = Transform::from_scale(scale, scale).post_translate(x, y);
        let paint = PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..Default::default()
        };
        layer.draw_pixmap(0, 0, image.as_ref(), &paint, transform, None);
    }
}
