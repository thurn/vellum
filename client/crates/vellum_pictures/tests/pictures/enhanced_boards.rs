//! Every gated board draws in the Enhanced tier, multisampled and with bloom, on a device with
//! wgpu's default limits. The renderer records a validation error nobody captures (`fault`), so
//! a pass, target or pipeline the Enhanced tier gets wrong on a real board fails the test.

use kit_base::atlas::Tier;
use vellum_inspect::gate::{BOARDS, Playback, TARGET, rank};
use vellum_render::{Limits, Renderer, Target};

#[test]
fn every_gated_board_draws_in_enhanced_on_a_full_device() {
    let lighting = vellum_inspect::data::checkout().expect("tuning").lighting;
    let mut renderer =
        Renderer::headless(Limits::Default, lighting).expect("a GPU adapter and device");
    assert!(
        renderer.enhanced_available(),
        "the adapter {:?} has no Enhanced support",
        renderer.adapter()
    );
    let [width, height] = TARGET;
    let mut target = Target::offscreen(&renderer, width, height);
    for name in BOARDS {
        // The frames with the most work, which hold the most records.
        let ranked = rank(name).expect("a gated board");
        let mut playback = Playback::new(name)
            .expect("a gated board")
            .with_tier(Tier::Enhanced);
        let mut drawn = 0;
        while let Some(moment) = playback.moment() {
            playback.handle();
            let frame = playback.frame();
            if ranked.contains(&moment.frame) {
                assert_eq!(frame.tier, Tier::Enhanced, "{name}: the frame's tier");
                renderer.render(frame, &mut target);
                drawn += 1;
            }
        }
        renderer.finish();
        assert_eq!(renderer.fault(), None, "{name}: the GPU reported a fault");
        assert_eq!(drawn, ranked.len(), "{name}: every ranked frame was drawn");
    }
}

// Only a renderer can count the submissions that split ordinary text
// and icons around lit controls. Use the same limit as the board gate.
#[test]
fn the_menu_and_table_surfaces_stay_inside_the_draw_budget() {
    use app_client::driver::Page;
    use kit_base::data::profiles::SizeClass;
    use kit_ui::input::{KeyCode, Nav};
    use vellum_inspect::pages;
    use vellum_protocol::protocol::Side;

    let limits = vellum_test_files::read_to_string("data/client/budgets.json").unwrap();
    let limits: serde_json::Value = serde_json::from_str(&limits).unwrap();
    let max = limits["enhanced"]["draw_calls"]["max"].as_u64().unwrap();
    let lighting = vellum_inspect::data::checkout().expect("tuning").lighting;
    let mut renderer = Renderer::headless(Limits::Default, lighting).expect("a GPU");
    let mut target = Target::offscreen(
        &renderer,
        super::WINDOW.width as u32,
        super::WINDOW.height as u32,
    );
    let mut counts = Vec::new();
    for tier in [Tier::Baseline, Tier::Enhanced] {
        let mut page = pages::page("screen/start", Side::YOU, SizeClass::Regular, super::WINDOW)
            .unwrap()
            .with_tier(tier);
        let mut measure = |page: &mut Page, name| {
            page.still();
            let frame = page.frame();
            assert!(!frame.menu_faces.is_empty());
            let drawn = renderer.render(frame, &mut target);
            counts.push((tier, name, drawn.draw_calls));
        };
        measure(&mut page, "Home");
        page.press("button \"Settings\"");
        measure(&mut page, "Settings");
        page.key(KeyCode::Tab);
        for _ in 0..3 {
            page.nav(Nav::Down);
        }
        page.nav(Nav::Confirm);
        page.still();
        // 85% of the 1600 x 900 pixels the display draws, as the list labels it.
        page.find("menuitem \"1360 x 765\"");
        measure(&mut page, "Resolution");
        // HUD buttons over the table with no card: lit faces only in Enhanced.
        let mut table = vellum_inspect::scene::Scene::open_in_tier(
            "story/kit_ui/table-surfaces",
            Side::YOU,
            Some(SizeClass::Regular),
            super::WINDOW,
            1.0,
            tier,
        )
        .unwrap();
        let frame = table.frame();
        let bare = frame.menu_faces.iter().filter(|face| face.bare).count();
        assert_eq!(bare, if tier == Tier::Enhanced { 3 } else { 0 });
        assert_eq!(bare, frame.menu_faces.len());
        let drawn = renderer.render(frame, &mut target);
        counts.push((tier, "Table surfaces", drawn.draw_calls));
    }
    renderer.finish();
    assert_eq!(renderer.fault(), None);
    println!("Menu draw calls {counts:?}");
    assert!(
        counts
            .iter()
            .all(|&(tier, _, draws)| tier != Tier::Enhanced || u64::from(draws) <= max),
        "limit {max}, measured {counts:?}"
    );
}
