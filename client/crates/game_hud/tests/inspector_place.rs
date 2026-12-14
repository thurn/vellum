//! Placement tests for the single-face and dual-face ("Transformed From") inspector.

#[path = "../../../test_profiles.rs"]
mod test_profiles;

use game_hud::hud::inspector::{
    Placed, stage_place as place_in, stage_place_with_extra as place_with_extra_in,
};
use glam::Vec2;
use kit_base::data::Card;
use kit_base::data::profiles::Profiles;
use kit_ui::input::{Rect, Size};
use test_profiles::SHIPPED;

fn window(width: f32, height: f32) -> Rect {
    Rect {
        width,
        height,
        ..Rect::default()
    }
}

fn stage_place(area: Rect, x: f32, taken: bool, targets: &[Rect], dual: bool) -> Placed {
    let card = include_str!("../../../../data/client/card.json");
    let card = Card::parse(card).expect("repository card");
    let profiles = Profiles::parse(&SHIPPED, card).expect("repository profiles");
    let data = profiles.for_size(Size {
        width: area.width,
        height: area.height,
    });
    place_in(
        area,
        (data.table.inspector.expect("inspector metrics"), card),
        (x, Vec2::ZERO),
        taken,
        targets,
        dual,
    )
}

fn stage_place_with_extra(
    area: Rect,
    x: f32,
    taken: bool,
    targets: &[Rect],
    dual: bool,
    extra_height: f32,
) -> Placed {
    stage_place_fixed(area, x, taken, (targets, &[]), dual, extra_height)
}

fn stage_place_fixed(
    area: Rect,
    x: f32,
    taken: bool,
    targets: (&[Rect], &[Rect]),
    dual: bool,
    extra_height: f32,
) -> Placed {
    let card = include_str!("../../../../data/client/card.json");
    let card = Card::parse(card).expect("repository card");
    let profiles = Profiles::parse(&SHIPPED, card).expect("repository profiles");
    let data = profiles.for_size(Size {
        width: area.width,
        height: area.height,
    });
    place_with_extra_in(
        area,
        (data.table.inspector.expect("inspector metrics"), card),
        (x, Vec2::ZERO),
        taken,
        targets,
        dual,
        extra_height,
    )
}

#[test]
fn a_card_on_the_right_puts_it_on_the_left_and_the_left_on_the_right() {
    let window = window(1600.0, 900.0);
    let on_left = stage_place(window, 1200.0, false, &[], false);
    assert_eq!(
        on_left,
        Placed {
            offset: Vec2::new(24.0, 118.0),
            panel_width: 330.0,
            on_left: true,
        }
    );
    let on_right = stage_place(window, 300.0, false, &[], false);
    assert_eq!(on_right.offset, Vec2::new(1600.0 - 330.0 - 24.0, 118.0));
    assert!(!on_right.on_left);
}

#[test]
fn a_taken_right_puts_it_between_the_orbs_and_the_stack() {
    let placed = stage_place(window(1600.0, 900.0), 300.0, true, &[], false);
    assert_eq!(placed.offset, Vec2::new(940.0, 172.0));
    assert!((placed.panel_width - (1284.0 - 54.0 - 940.0)).abs() < 1e-3);
}

#[test]
fn a_target_under_one_side_sends_it_to_the_other() {
    let target = Rect {
        x: 1300.0,
        y: 200.0,
        width: 100.0,
        height: 140.0,
    };
    let placed = stage_place(window(1600.0, 900.0), 300.0, false, &[target], false);
    assert!((placed.offset.x - 24.0).abs() < 1e-3, "{placed:?}");
}

#[test]
fn a_window_twice_the_size_doubles_every_number() {
    let small = stage_place(window(1600.0, 900.0), 300.0, true, &[], false);
    let large = stage_place(window(3200.0, 1800.0), 600.0, true, &[], false);
    assert!((large.offset - small.offset * 2.0).length() < 1e-3);
    assert!((large.panel_width - small.panel_width * 2.0).abs() < 1e-3);
}

#[test]
fn dual_inspector_stays_inside_regular_and_compact_areas() {
    for (w, h, x, taken) in [
        (1600.0, 900.0, 300.0, false),
        (1600.0, 900.0, 1200.0, false),
        (1600.0, 900.0, 300.0, true),
        (393.0, 759.0, 100.0, false),
        (393.0, 759.0, 300.0, true),
    ] {
        let placed = stage_place(window(w, h), x, taken, &[], true);
        let total = 2.0 * placed.panel_width + kit_base::tokens::space::S;
        assert!(placed.offset.x >= 0.0, "{w}x{h} taken={taken}: {placed:?}");
        assert!(
            placed.offset.x + total <= w + 1e-3,
            "{w}x{h} taken={taken}: {placed:?}"
        );
        assert!(placed.panel_width > 100.0, "{w}x{h}: {placed:?}");
    }
}

#[test]
fn fallback_when_all_sides_overlap_still_minimizes_covered_area() {
    let phase_stop = Rect {
        x: 566.0,
        y: 108.0,
        width: 22.0,
        height: 22.0,
    };
    let left_card = Rect {
        x: 332.0,
        y: 192.0,
        width: 249.0,
        height: 339.0,
    };
    let right_card = Rect {
        x: 858.0,
        y: 192.0,
        width: 249.0,
        height: 339.0,
    };
    let view_battlefield = Rect {
        x: 1150.0,
        y: 104.0,
        width: 208.0,
        height: 48.0,
    };
    let placed = stage_place(
        window(1440.0, 900.0),
        955.0,
        false,
        &[phase_stop, left_card, right_card, view_battlefield],
        true,
    );
    let total_width = 2.0 * placed.panel_width + kit_base::tokens::space::S;
    assert!(
        placed.offset.x + total_width <= phase_stop.x
            || placed.offset.x >= phase_stop.x + phase_stop.width,
        "fallback inspector {placed:?} overlaps phase stop {phase_stop:?}"
    );
}

#[test]
fn dual_inspector_narrows_to_clear_modal_buttons_and_phase_toggles() {
    let controls = [
        Rect {
            x: 480.0,
            y: 207.0,
            width: 233.0,
            height: 311.0,
        },
        Rect {
            x: 727.0,
            y: 207.0,
            width: 233.0,
            height: 311.0,
        },
        Rect {
            x: 1150.0,
            y: 104.0,
            width: 208.0,
            height: 48.0,
        },
        Rect {
            x: 566.0,
            y: 108.0,
            width: 22.0,
            height: 22.0,
        },
    ];
    let placed = stage_place(window(1440.0, 900.0), 884.0, false, &controls, true);
    let total = 2.0 * placed.panel_width + kit_base::tokens::space::S;
    assert!(
        placed.offset.x + total <= 480.0 + 1e-3,
        "dual inspector must clear the modal button and phase toggle: {placed:?}"
    );
}

#[test]
fn tall_inspector_moves_off_bottom_button_and_stays_in_window() {
    let submit = Rect {
        x: 1151.0,
        y: 765.0,
        width: 250.0,
        height: 48.0,
    };
    let log_toggle = Rect {
        x: 18.0,
        y: 18.0,
        width: 44.0,
        height: 44.0,
    };
    let placed = stage_place_with_extra(
        window(1440.0, 900.0),
        591.0,
        false,
        &[submit, log_toggle],
        false,
        360.0,
    );
    assert!(
        placed.on_left,
        "tall inspector should move left to clear Submit 0: {placed:?}"
    );
    assert!(
        placed.offset.y >= log_toggle.y + log_toggle.height - 1e-3,
        "tall inspector should stay below the log toggle: {placed:?}"
    );
    assert!(
        placed.offset.y < 118.0,
        "tall inspector should shift up so its bottom stays inside the window: {placed:?}"
    );
}

#[test]
fn tall_inspector_keeps_off_log_toggle_among_hand_and_buttons() {
    // A card of the viewer's hand hovered while a prompt shows three buttons at the lower
    // right, four hand cards at the lower left, the phase toggles and the log toggle.
    let r = |x: f32, y: f32, width: f32, height: f32| Rect {
        x,
        y,
        width,
        height,
    };
    let controls = [
        r(397.9363, 577.07043, 134.41586, 85.89087),
        r(290.91373, 560.6103, 103.14081, 119.96814),
        r(185.23392, 560.78705, 106.04608, 119.95032),
        r(79.59436, 560.96375, 108.94922, 119.932_556),
        r(1133.4463, 652.15, 267.5537, 44.85),
        r(1133.4463, 707.0, 267.5537, 48.0),
        r(1133.4463, 765.0, 267.5537, 48.0),
        r(597.1289, 644.6747, 22.0, 22.0),
        r(790.1289, 672.6747, 22.0, 22.0),
        r(597.1289, 80.41614, 22.0, 22.0),
        r(852.1289, 108.41614, 22.0, 22.0),
    ];
    let toggle = r(18.0, 18.0, 44.0, 44.0);
    let placed = stage_place_fixed(
        window(1440.0, 900.0),
        385.26883,
        true,
        (&controls, &[toggle]),
        false,
        284.3999,
    );
    assert!(
        placed.offset.y >= toggle.y + toggle.height - 1e-3
            || placed.offset.x >= toggle.x + toggle.width,
        "the inspector must not cover the log toggle: {placed:?}"
    );
}
