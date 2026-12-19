//! The smoke round a summoning-sick creature stands out from Vellum's dark table.
//!
//! Players reported five times that the effect was hard to see. The last time, the smoke was
//! dark, as Arena's is on its light table, and on Vellum's dark teal table it was only about
//! 1.75:1 darker than the felt around it, so it read as a faint shadow. Dark smoke on that table
//! can never reach much more than 2:1, so the smoke is now pale. This test draws the smoke as
//! `game_table` does, in the token's color, over the table's color, at many moments of its loop,
//! and measures the luminance contrast of the band just outside the card's edge.

use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_base::tokens::color;
use kit_frame::frame::{Band, Draw, Vfx, vfx};

use super::enhanced::enhanced;
use super::render::{Picture, draw_in, overhead, rectangle};

/// The table's color round the player's creatures, read from the Enhanced picture of the
/// reported moment (1728x1117 at scale 2).
const TABLE: [u8; 3] = [46, 80, 82];
/// A card's size in millimetres; the camera shows one millimetre per pixel.
const CARD: Vec2 = Vec2::new(63.0, 88.0);
/// The moments of the smoke's loop that are drawn, spread over its 20 s turn.
const MOMENTS: u16 = 8;
/// The smallest mean contrast of the band round the card at any moment. Dark smoke measured
/// about 1.75:1 (and darker than the table), and the pale smoke measured 2.7:1 to 3.2:1 on the
/// reported picture.
const LEAST_CONTRAST: f32 = 2.0;

/// The relative luminance of an sRGB color, as WCAG defines it for contrast.
fn luminance(rgb: [u8; 3]) -> f32 {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

/// The smoke drawn round a card centred on the table, at `time_s` into its loop.
fn smoke(renderer: &mut vellum_render::Renderer, time_s: f32) -> Picture {
    let size = CARD + Vec2::splat(2.0 * vfx::SICKNESS_SMOKE_PAD * CARD.x);
    let transform = Affine3A::from_scale_rotation_translation(
        size.extend(1.0),
        Quat::IDENTITY,
        Vec3::new(0.0, 0.0, 1.0),
    );
    let params = [time_s, 1.0, 0.3, size.y / size.x];
    let draw = Draw::vfx(transform, color::SICKNESS_SMOKE, Vfx::SicknessSmoke, params);
    let table = rectangle(Vec2::ZERO, Vec2::splat(400.0), 0.0, TABLE);
    let records = [(Band::Opaque, table), (Band::TableMarks, draw)];
    draw_in(Tier::Enhanced, renderer, overhead(), (200, 200), &records).0
}

/// The mean luminance of the band 0.05 to 0.12 card widths outside the card's edges, past the
/// dark rim that lies along the frame.
fn band(picture: &Picture) -> f32 {
    let half = CARD / 2.0;
    let mut sum = 0.0;
    let mut count = 0.0;
    for out in [0.05, 0.08, 0.12] {
        let reach = half + Vec2::splat(out * CARD.x);
        for step in -20..=20 {
            let share = step as f32 / 20.0;
            for (x, y) in [
                (share * half.x, reach.y),
                (share * half.x, -reach.y),
                (reach.x, share * half.y),
                (-reach.x, share * half.y),
            ] {
                sum += luminance(picture.overhead(x, y));
                count += 1.0;
            }
        }
    }
    sum / count
}

#[test]
fn the_sickness_smoke_is_pale_and_stands_out_from_the_table() {
    let mut renderer = enhanced();
    let table = luminance(TABLE);
    for moment in 0..MOMENTS {
        let time_s = 20.0 * f32::from(moment) / f32::from(MOMENTS);
        let smoke = band(&smoke(&mut renderer, time_s));
        let contrast = (smoke + 0.05) / (table + 0.05);
        assert!(
            contrast >= LEAST_CONTRAST,
            "at {time_s} s the smoke's band has luminance {smoke:.3} against the table's \
             {table:.3}, a contrast of {contrast:.2}:1 where at least {LEAST_CONTRAST}:1 is needed"
        );
    }
}
