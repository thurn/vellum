//! The installer's pictures, drawn once for the display's scale: the purple Vellum card, with the
//! app icon's folded V on it, and the backdrop, which has the macOS disk image's outlined cards.

use std::io::Cursor;

use ab_glyph::{FontRef, VariableFont};

use super::canvas::{Canvas, Rect, Sprite, mix};
use super::scene::{HEIGHT, WIDTH};

/// The card's width and height, in logical points. A Magic card is 63 by 88 mm.
const CARD: (f32, f32) = (112.0, 156.0);
/// The transparent margin round the card, which holds its shadow.
const MARGIN: f32 = 26.0;

pub const LAVENDER: u32 = 0x00d9_cdff;
const BORDER: u32 = 0x0017_0a33;
const BRIGHT: u32 = 0x0078_41c9;
const DEEP: u32 = 0x002b_0f60;

pub struct Art {
    pub card: Sprite,
    pub backdrop: Vec<u32>,
    pub title: FontRef<'static>,
    pub text: FontRef<'static>,
}

impl Art {
    /// Draws everything for a window of `width` by `height` pixels at `scale` pixels per point.
    pub fn new(width: usize, height: usize, scale: f32) -> Self {
        let font = |bytes| FontRef::try_from_slice(bytes).expect("a bundled font");
        let mut title = font(include_bytes!("../../../kit_base/fonts/Cinzel.ttf"));
        title.set_variation(b"wght", 600.0);
        Self {
            card: card(scale),
            backdrop: backdrop(width, height, scale),
            title,
            text: font(include_bytes!("../../../kit_base/fonts/OpenSans.ttf")),
        }
    }
}

/// The icon's V as straight-alpha RGBA.
fn letter() -> (usize, usize, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(include_bytes!("v.png")))
        .read_info()
        .expect("the bundled V");
    let mut rgba = vec![0; reader.output_buffer_size().expect("the bundled V's size")];
    let info = reader.next_frame(&mut rgba).expect("the bundled V");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width as usize, info.height as usize, rgba)
}

/// The V's color and opacity round `(u, v)` in its own pixels, averaged over a square `reach`
/// wide, so that its edges stay smooth at every size.
fn sample(
    (width, height, rgba): &(usize, usize, Vec<u8>),
    u: f32,
    v: f32,
    reach: f32,
) -> (u32, f32) {
    let mut sum = [0.0_f32; 4];
    for step in 0..9 {
        let x = u + ((step % 3) as f32 - 1.0) * reach / 3.0 - 0.5;
        let y = v + ((step / 3) as f32 - 1.0) * reach / 3.0 - 0.5;
        if x < 0.0 || y < 0.0 || x >= (width - 1) as f32 || y >= (height - 1) as f32 {
            continue;
        }
        let (fx, fy) = (x.fract(), y.fract());
        for (dx, dy, weight) in [
            (0, 0, (1.0 - fx) * (1.0 - fy)),
            (1, 0, fx * (1.0 - fy)),
            (0, 1, (1.0 - fx) * fy),
            (1, 1, fx * fy),
        ] {
            let pixel = &rgba[((y as usize + dy) * width + x as usize + dx) * 4..][..4];
            let alpha = f32::from(pixel[3]) * weight;
            for channel in 0..3 {
                sum[channel] += f32::from(pixel[channel]) * alpha;
            }
            sum[3] += alpha;
        }
    }
    let part = |channel: usize| (sum[channel] / sum[3].max(0.001)) as u32;
    (
        part(0) << 16 | part(1) << 8 | part(2),
        sum[3] / (9.0 * 255.0),
    )
}

fn card(scale: f32) -> Sprite {
    let rect = Rect(MARGIN, MARGIN, CARD.0, CARD.1);
    let width = ((CARD.0 + 2.0 * MARGIN) * scale) as usize;
    let height = ((CARD.1 + 2.0 * MARGIN) * scale) as usize;
    let letter = letter();
    let drawn = CARD.0 * 0.74;
    let ratio = letter.0 as f32 / drawn;
    let drawn_height = letter.1 as f32 / ratio;
    let left = MARGIN + (CARD.0 - drawn) / 2.0;
    let top = MARGIN + (CARD.1 - drawn_height) / 2.0 + 3.0;

    let mut pixels = vec![0; width * height];
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let x = ((index % width) as f32 + 0.5) / scale;
        let y = ((index / width) as f32 + 0.5) / scale;
        let edge = rect.distance(8.0, x, y);
        let below = rect.distance(8.0, x, y - 7.0);
        let shadow = 0.55 * (1.0 - (below + 5.0) / 23.0).clamp(0.0, 1.0).powi(2);
        let inside = (0.5 - edge * scale).clamp(0.0, 1.0);

        // The printed panel: the icon's purple glow under a faint lattice.
        let away = ((x - MARGIN) / CARD.0 - 0.5).hypot((y - MARGIN) / CARD.1 - 0.42);
        let mut color = mix(BRIGHT, DEEP, (away * 1.65).powf(1.2));
        let strand = |along: f32| (1.0 - ((along / 11.0).fract() - 0.5).abs() * 16.0).max(0.0);
        let lattice = strand(x + y).max(strand(x - y + 200.0));
        color = mix(color, LAVENDER, 0.09 * lattice);
        // A dark border with a lavender line inside it and light on the outer edge.
        let line = |at: f32| (1.0 - (edge - at).abs() * scale.max(1.3)).max(0.0);
        color = mix(color, BORDER, ((edge + 6.0) * scale + 0.5).clamp(0.0, 1.0));
        color = mix(color, LAVENDER, 0.62 * line(-6.5));
        color = mix(color, LAVENDER, 0.5 * line(-0.6) * (1.3 - y / 200.0));

        // The V, on its own soft shadow.
        let (u, v) = ((x - left) * ratio, (y - top) * ratio);
        let reach = ratio / scale;
        let cast = [(0.0, 3.0), (-1.5, 4.0), (1.5, 4.0), (0.0, 5.5)]
            .iter()
            .map(|(dx, dy)| sample(&letter, u - dx * ratio, v - dy * ratio, reach).1)
            .sum::<f32>();
        color = mix(color, 0x000a_0320, 0.13 * cast);
        let (ink, cover) = sample(&letter, u, v, reach);
        color = mix(color, ink, cover);

        let alpha = inside + (1.0 - inside) * shadow;
        let channel = |shift: u32| {
            let straight = (color >> shift & 0xff) as f32;
            ((straight * inside).round() as u32) << shift
        };
        *pixel = ((alpha * 255.0).round() as u32) << 24 | channel(16) | channel(8) | channel(0);
    }
    Sprite {
        width,
        height,
        pixels,
    }
}

/// A purple field lit from behind the cards. Its colors differ by less than one step of an 8-bit
/// channel between neighboring rows, so each pixel is rounded up or down at random, without
/// which the field shows bands.
fn backdrop(width: usize, height: usize, scale: f32) -> Vec<u32> {
    const TOP: [f32; 3] = [66.0, 40.0, 122.0];
    const BOTTOM: [f32; 3] = [21.0, 13.0, 43.0];
    const LIGHT: [f32; 3] = [98.0, 58.0, 178.0];
    let mut pixels = vec![0; width * height];
    let mut noise = 0x9e37_79b9_u32;
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let x = ((index % width) as f32 + 0.5) / scale;
        let y = ((index / width) as f32 + 0.5) / scale;
        let down = (y / HEIGHT).clamp(0.0, 1.0).powf(0.85);
        let away = ((x - WIDTH / 2.0) / 300.0).hypot((y - 132.0) / 190.0);
        let light = 0.62 * (1.0 - away).max(0.0).powf(1.5);
        *pixel = (0..3).fold(0, |packed, channel| {
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            let base = TOP[channel] + (BOTTOM[channel] - TOP[channel]) * down;
            let lit = base + (LIGHT[channel] - base) * light;
            packed << 8 | (lit + (noise >> 24) as f32 / 256.0).min(255.0) as u32
        });
    }
    let mut canvas = Canvas {
        pixels: &mut pixels,
        width,
        height,
        scale,
    };
    for (x, y, turn, alpha) in [
        (58.0, 74.0, -0.2_f32, 0.2),
        (22.0, 58.0, -0.46, 0.12),
        (582.0, 74.0, 0.2, 0.2),
        (618.0, 58.0, 0.46, 0.12),
        (36.0, 352.0, 0.32, 0.09),
        (604.0, 352.0, -0.32, 0.09),
    ] {
        let (sin, cos) = turn.sin_cos();
        let outline = Rect(-44.0, -61.0, 88.0, 122.0);
        canvas.shade(Rect(0.0, 0.0, WIDTH, HEIGHT), |px, py, under| {
            let (dx, dy) = (px - x, py - y);
            let edge = outline.distance(7.0, dx * cos + dy * sin, dy * cos - dx * sin);
            mix(
                under,
                LAVENDER,
                alpha * (1.0 - edge.abs() * scale.min(1.5)).max(0.0),
            )
        });
    }
    pixels
}
