//! Off-screen replay. Only the demonstration shortens the inactivity thresholds.
use pawser_animation::{Player, Pose};
use pawser_core::{BehaviorConfig, BehaviorEngine, CoreEvent, LogicalPoint, Timestamp};
use pawser_renderer::Sprites;
use std::{fs, io::BufWriter, path::Path, time::Duration};
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Transform};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 128;

fn timeline<'a>(player: &mut Player<'a>) -> Vec<(Pose<'a>, u16)> {
    let mut result = Vec::new();
    // Merge synthetic 50 Hz pointer samples with exact frame and behavior deadlines.
    let mut samples = (0..=1680_u64)
        .step_by(20)
        .chain((5600..=7600).step_by(20))
        .peekable();
    let mut ms = 0;
    while ms < 8000 {
        let at = Timestamp::from_millis(ms);
        let event = if samples.next_if_eq(&ms).is_some() {
            let x = match ms {
                0..=1200 => 100. + ms as f64 * 0.125,
                1201..=1680 => 250. + (ms - 1200) as f64 * 0.7,
                5600..=7400 => 582. - (ms - 5600) as f64 * 492. / 1800.,
                _ => 90. + (ms - 7400) as f64 * 0.05,
            };
            CoreEvent::PointerMoved {
                at,
                position: LogicalPoint::new(x, 88.),
            }
        } else {
            CoreEvent::Tick { at }
        };
        let pose = player.handle(event).unwrap();
        let mut next = samples.peek().copied().unwrap_or(8000);
        if let Some(deadline) = pose.next_update_at {
            next = next.min(deadline.as_millis() as u64);
        }
        result.push((pose, (next - ms) as u16));
        ms = next;
    }
    result
}

fn scene(layer: &Pixmap, pointer: LogicalPoint) -> Pixmap {
    let mut canvas = Pixmap::new(WIDTH, HEIGHT).unwrap();
    canvas.fill(Color::from_rgba8(37, 39, 63, 255));
    canvas.draw_pixmap(
        0,
        0,
        layer.as_ref(),
        &Default::default(),
        Transform::identity(),
        None,
    );
    let mut cursor = PathBuilder::new();
    cursor.move_to(0., 0.);
    cursor.line_to(2., 20.);
    cursor.line_to(7., 13.);
    cursor.line_to(16., 12.);
    cursor.close();
    let mut paint = Paint::default();
    paint.set_color_rgba8(252, 246, 225, 255);
    canvas.fill_path(
        &cursor.finish().unwrap(),
        &paint,
        Default::default(),
        Transform::from_translate(pointer.x as f32, pointer.y as f32),
        None,
    );
    canvas
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pets/mochi");
    let (pet, sprites) = Sprites::load(&fs::read(root.join("pet.json"))?, |name| {
        fs::read(root.join(name)).ok()
    })
    .map_err(|e| format!("{e:?}"))?;
    let engine = BehaviorEngine::new(BehaviorConfig {
        rest_after: Duration::from_millis(700),
        sleep_after: Duration::from_millis(1500),
        ..Default::default()
    })
    .unwrap();
    let poses = timeline(&mut Player::new(&pet, engine));
    fs::create_dir_all("target")?;
    let mut encoder = png::Encoder::new(
        BufWriter::new(fs::File::create("target/mochi-replay.png")?),
        WIDTH,
        HEIGHT,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_animated(poses.len() as u32, 0)?;
    let mut writer = encoder.write_header()?;
    let mut layer = Pixmap::new(WIDTH, HEIGHT).unwrap();
    for (pose, delay) in poses {
        sprites.draw(&mut layer, Some(pose), 64);
        writer.set_frame_delay(delay, 1000)?;
        writer.write_image_data(scene(&layer, pose.pointer).data())?;
    }
    writer.finish()?;
    Ok(())
}
