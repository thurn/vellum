//! Layout checks cannot see the brass wheels or where the glass ends.
use glam::{Affine3A, Vec2, Vec3};
use kit_base::atlas::Tier;
use kit_base::table_scene::{TABLE_SCENES, TableScene};
use kit_frame::frame::{Band, Draw, Frame, FrameBuilder};
use vellum_render::{Renderer, Target};

use super::render::{BOTH, Picture, overhead, renderer};

fn table(renderer: &mut Renderer, tier: Tier, shake: Vec2) -> Picture {
    table_in(renderer, TableScene::default(), tier, shake)
}

fn table_in(renderer: &mut Renderer, scene: TableScene, tier: Tier, shake: Vec2) -> Picture {
    let mut frame = Frame::with_capacity(0, 1, 0);
    let mut builder = FrameBuilder::new(&mut frame, tier, crate::card());
    builder.table_scene(scene);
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
fn both_tiers_draw_the_brass_wheels_and_steel_dial_on_the_same_device() {
    for limits in BOTH {
        let mut renderer = renderer(limits);
        for tier in [Tier::Baseline, Tier::Enhanced, Tier::Baseline] {
            let still = table(&mut renderer, tier, Vec2::ZERO);
            // Sample the plate away from the divider and the brass rims.
            for (x, y) in [(96, 50), (160, 68), (224, 130)] {
                let [r, g, b] = still.at(x, y);
                assert!(
                    r > 24 && r <= g && g <= b && b - r < 14,
                    "{limits:?} {tier:?} expected gray steel at {x},{y}, saw {r},{g},{b}"
                );
            }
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

// A story's element tree cannot see streaks in the silver. Compare an area of
// bare plate large enough to resolve the grain, away from the divider and gears.
#[test]
fn enhanced_steel_has_the_same_finish_across_device_profiles() {
    let plate = Draw::tabletop(Affine3A::from_translation(Vec3::NEG_Z), [255; 4]);
    let mut camera = overhead();
    camera.x_axis.x *= 9. / 16.;
    let draw = |mut renderer: Renderer| {
        // Match the internal resolution and antialiasing while keeping each
        // device's material shader.
        let mut lighting = crate::lighting();
        lighting.enhanced.mobile.samples = 1;
        renderer.set_lighting(lighting.effective(true));
        super::render::draw_in(
            Tier::Enhanced,
            &mut renderer,
            camera,
            (1024, 576),
            &[(Band::Opaque, plate)],
        )
        .0
    };
    let full = draw(super::enhanced::enhanced());
    let mobile = draw(super::enhanced::mobile());
    // Allow one level of rounding on average in the steel's green channel.
    let mut difference = 0;
    let mut pixels = 0;
    for y in 120..230 {
        for x in 240..380 {
            difference += u32::from(full.at(x, y)[1].abs_diff(mobile.at(x, y)[1]));
            pixels += 1;
        }
    }
    assert!(
        difference <= pixels,
        "green channel differed by {difference} levels over {pixels} pixels"
    );
}

/// Every registered gameplay background draws a table in both tiers, and the renderer, which
/// keeps one built scene per background and tier, draws the same picture when a frame comes
/// back to a background and tier it drew before.
#[test]
fn every_table_scene_draws_in_both_tiers() {
    for limits in BOTH {
        let mut renderer = renderer(limits);
        for &scene in TABLE_SCENES {
            for tier in [Tier::Baseline, Tier::Enhanced] {
                let first = table_in(&mut renderer, scene, tier, Vec2::ZERO);
                let lit = first.pixels.chunks(4).filter(|p| p[..3] != [0; 3]).count();
                assert!(
                    lit * 2 > first.pixels.len() / 4,
                    "{limits:?} {scene:?} {tier:?} drew no table"
                );
                for &other in TABLE_SCENES {
                    for other_tier in [Tier::Baseline, Tier::Enhanced] {
                        table_in(&mut renderer, other, other_tier, Vec2::ZERO);
                    }
                }
                let again = table_in(&mut renderer, scene, tier, Vec2::ZERO);
                assert!(
                    first.pixels == again.pixels,
                    "{limits:?} {scene:?} {tier:?} changed after drawing the others"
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

// The element tree cannot see a wheel. On an ultrawide table a turn must
// still move the spokes at the rim and leave the opposite wheel alone.
#[test]
fn winding_one_clockwork_wheel_on_an_ultrawide_table() {
    let mut renderer = renderer(BOTH[0]);
    let mut frame = Frame::with_capacity(0, 1, 0);
    let mut camera = overhead();
    camera.x_axis.x *= 9. / 32.;
    let mut target = Target::offscreen(&renderer, 640, 180);
    let mut wind = |angle| {
        let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
        builder.camera(camera);
        builder.winding([angle, 0.]);
        builder.draw(
            Band::Opaque,
            Draw::tabletop(Affine3A::from_translation(Vec3::NEG_Z), [255; 4]),
        );
        renderer.render(builder.finish(), &mut target);
        Picture {
            pixels: renderer.read(&target),
            width: 640,
        }
    };
    let still = wind(0.);
    let turned = wind(0.45);
    let mut changed = 0;
    for x in 0..55 {
        for y in 70..110 {
            if !super::enhanced::within(still.at(x, y), turned.at(x, y), 5) {
                changed += 1;
            }
            assert_eq!(still.at(639 - x, y), turned.at(639 - x, y));
        }
    }
    assert!(changed > 60, "only {changed} pixels moved on the left");
}
