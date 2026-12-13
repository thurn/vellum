//! Outer box shadows drawn on black, checked by sampling single pixels. The vertex shader keeps
//! only the part of a shadow's quad that can show past the element's box (`shadow_strip` in
//! `src/shader.wgsl`); these tests check that the part it drops was dark and the part it keeps
//! still shows the shadow.

use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_base::paint::Shadow;
use kit_frame::frame::{Band, Draw, box_shadow_reach};

use crate::render::{BOTH, draw_in, overhead, renderer};

/// The box every shadow here belongs to: 160 by 40 points, centred on the overhead camera's
/// origin, where a point is a pixel.
const BOX: Vec2 = Vec2::new(160.0, 40.0);

/// The flat-layer record of `shadow` cast by `BOX` with corners of `radius`.
fn shadow_of(shadow: &Shadow, radius: f32) -> (Band, Draw) {
    let reach = box_shadow_reach(shadow);
    // CSS moves a shadow down for a positive `y`; the overhead camera's y runs up.
    let transform = Affine3A::from_scale_rotation_translation(
        (BOX + Vec2::splat(2.0 * reach)).extend(1.0),
        Quat::IDENTITY,
        Vec3::new(shadow.x, -shadow.y, 500.0),
    );
    let draw = Draw::box_shadow(transform, shadow.color, BOX, radius, shadow, radius);
    (Band::Layer, draw)
}

fn lit(pixel: [u8; 3]) -> bool {
    pixel.iter().any(|&channel| channel > 40)
}

/// A turn banner's band has a line one point high above and below it, drawn as two shadows
/// moved up and down by a point. The rows past the box still show them, and the box does not.
#[test]
fn a_hairline_shadow_shows_only_past_its_box() {
    let below = Shadow::new(0.0, 1.0, 0.0, [255, 0, 0, 255]);
    let above = Shadow::new(0.0, -1.0, 0.0, [0, 255, 0, 255]);
    for limits in BOTH {
        let mut renderer = renderer(limits);
        let records = [shadow_of(&below, 0.0), shadow_of(&above, 0.0)];
        let (picture, _) = draw_in(
            Tier::Baseline,
            &mut renderer,
            overhead(),
            (200, 200),
            &records,
        );
        for x in [-78.0, 0.0, 78.0] {
            // Each line covers the row of pixels just past the box.
            assert!(
                lit(picture.overhead(x, -20.5)),
                "{limits:?}: no line below at {x}"
            );
            assert!(
                lit(picture.overhead(x, 20.5)),
                "{limits:?}: no line above at {x}"
            );
            for y in [-17.0, 0.0, 17.0] {
                assert_eq!(
                    picture.overhead(x, y),
                    [0, 0, 0],
                    "{limits:?} at ({x}, {y})"
                );
            }
        }
        assert_eq!(picture.overhead(0.0, -23.0), [0, 0, 0], "{limits:?}");
        assert_eq!(picture.overhead(0.0, 23.0), [0, 0, 0], "{limits:?}");
    }
}

/// Where the box's corners are round, the shadow shows past them inside the rows the box spans,
/// and those rows are kept.
#[test]
fn a_shadow_shows_past_a_round_corner() {
    let above = Shadow::new(0.0, -4.0, 0.0, [0, 255, 0, 255]);
    for limits in BOTH {
        let mut renderer = renderer(limits);
        let records = [shadow_of(&above, 10.0)];
        let (picture, _) = draw_in(
            Tier::Baseline,
            &mut renderer,
            overhead(),
            (200, 200),
            &records,
        );
        // Inside the shadow's top left corner and outside the box's.
        assert!(lit(picture.overhead(-77.5, 17.5)), "{limits:?}");
        assert_eq!(picture.overhead(0.0, 10.0), [0, 0, 0], "{limits:?}");
    }
}

/// A blurred shadow reaches past every side of its box, so none of its quad is dropped.
#[test]
fn a_blurred_shadow_shows_on_every_side() {
    let around = Shadow::new(0.0, 0.0, 8.0, [255, 255, 255, 255]);
    for limits in BOTH {
        let mut renderer = renderer(limits);
        let records = [shadow_of(&around, 0.0)];
        let (picture, _) = draw_in(
            Tier::Baseline,
            &mut renderer,
            overhead(),
            (200, 200),
            &records,
        );
        for (x, y) in [(0.0, 22.0), (0.0, -22.0), (-82.0, 0.0), (82.0, 0.0)] {
            assert!(lit(picture.overhead(x, y)), "{limits:?} at ({x}, {y})");
        }
        assert_eq!(picture.overhead(0.0, 0.0), [0, 0, 0], "{limits:?}");
    }
}
