//! Players could barely see dark summoning-sickness smoke on the dark table. Pale smoke made
//! it readable, but it extended far enough to look like a thick halo around Dandân. Draw the
//! same effect as `game_table` and sample both the band and the table beyond it through the loop.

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
/// The maximum channel difference from the bare table past the outer wisps.
const TABLE_TOLERANCE: u8 = 2;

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

/// Samples the four edges at distances measured in card widths outside the frame.
fn edge_pixels<'a>(
    picture: &'a Picture,
    distances: &'a [f32],
) -> impl Iterator<Item = [u8; 3]> + 'a {
    let half = CARD / 2.0;
    distances.iter().flat_map(move |&distance| {
        let reach = half + Vec2::splat(distance * CARD.x);
        (-20..=20).flat_map(move |step| {
            let share = step as f32 / 20.0;
            [
                (share * half.x, reach.y),
                (share * half.x, -reach.y),
                (reach.x, share * half.y),
                (-reach.x, share * half.y),
            ]
            .map(|(x, y)| picture.overhead(x, y))
        })
    })
}

#[test]
fn the_sickness_smoke_is_visible_and_hugs_the_card_frame() {
    let mut renderer = enhanced();
    let table = luminance(TABLE);
    for moment in 0..MOMENTS {
        let time_s = 20.0 * f32::from(moment) / f32::from(MOMENTS);
        let picture = smoke(&mut renderer, time_s);
        let (total, count) = edge_pixels(&picture, &[0.03, 0.045, 0.06])
            .map(luminance)
            .fold((0.0, 0.0), |(total, count), light| {
                (total + light, count + 1.0)
            });
        let smoke = total / count;
        let contrast = (smoke + 0.05) / (table + 0.05);
        assert!(
            contrast >= LEAST_CONTRAST,
            "at {time_s} s the smoke's band has luminance {smoke:.3} against the table's \
             {table:.3}, a contrast of {contrast:.2}:1 where at least {LEAST_CONTRAST}:1 is needed"
        );
        let far_change = edge_pixels(&picture, &[0.12, 0.15, 0.18])
            .flat_map(|pixel| pixel.into_iter().zip(TABLE).map(|(a, b)| a.abs_diff(b)))
            .max()
            .unwrap();
        assert!(
            far_change <= TABLE_TOLERANCE,
            "at {time_s} s the smoke changes the table by {far_change} levels \
             at least 12% of a card width outside the frame"
        );
    }
}
