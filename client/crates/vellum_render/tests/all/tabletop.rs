//! Layout checks cannot see the brass wheels or where the glass ends.
use glam::{Affine3A, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_frame::frame::{Band, Draw, Frame, FrameBuilder};
use vellum_render::{Renderer, Target};

use super::render::{BOTH, Picture, overhead, renderer};

fn table(renderer: &mut Renderer, tier: Tier, shake: Vec2) -> Picture {
    let mut frame = Frame::with_capacity(0, 1, 0);
    let mut builder = FrameBuilder::new(&mut frame, tier, crate::card());
    builder.camera(overhead());
    builder.shake(shake);
    builder.draw(
        Band::Opaque,
        Draw::tabletop(Affine3A::from_translation(Vec3::NEG_Z), [255; 4]),
    );
    let mut target = Target::offscreen(renderer, 320, 180);
    renderer.render(builder.finish(), &mut target);
    Picture {
        pixels: renderer.read(&target),
        width: 320,
    }
}

#[test]
fn both_tiers_draw_the_brass_wheels_and_the_enamel_on_the_same_device() {
    for limits in BOTH {
        let mut renderer = renderer(limits);
        for tier in [Tier::Baseline, Tier::Enhanced, Tier::Baseline] {
            let still = table(&mut renderer, tier, Vec2::ZERO);
            let [r, g, b] = still.at(160, 90);
            assert!(g > r && b > r, "{limits:?} {tier:?} lost the enamel");
            let still = &still;
            for side in [0..50, 270..320] {
                let brass = side
                    .flat_map(|x| (78..102).map(move |y| still.at(x, y)))
                    .filter(|[r, _, b]| *r > b.saturating_add(24))
                    .count();
                assert!(
                    brass > 50,
                    "{limits:?} {tier:?} saw only {brass} brass pixels"
                );
            }
        }
    }
}

#[test]
fn a_shake_moves_the_tabletop_with_the_table() {
    for limits in BOTH {
        let mut renderer = renderer(limits);
        let still = table(&mut renderer, Tier::Baseline, Vec2::ZERO);
        let shaken = table(&mut renderer, Tier::Baseline, Vec2::new(12.0, -6.0));
        for (x, y) in [(20, 30), (100, 60), (250, 150), (15, 90)] {
            assert!(
                super::enhanced::within(shaken.at(x + 12, y - 6), still.at(x, y), 3),
                "{limits:?} at ({x}, {y})"
            );
        }
    }
}
