//! A new prompt tray's movement is limited to the cards in that tray.

use game_table::table::{Held, Placement, Table, TrayKind, Window};
use kit_base::pose::Curve;
use vellum_protocol::protocol::{CardType, ObjectId, Side, ZoneName};
use vellum_protocol::testing::ViewBuilder;

fn put_back(table: &mut Table, top: Vec<ObjectId>, hand: Vec<ObjectId>, now: u64) {
    let held = Held {
        piles: vec![top, hand],
        rooms: vec![Some(2), None],
        kind: TrayKind::PutBack,
        ..Held::default()
    };
    let poses = table.tray_poses(&held);
    table.lift(held, poses, (now, now + 200), Curve::EASE_OUT, None);
}

#[test]
fn a_new_tray_cannot_replay_the_movement_of_a_card_from_an_old_tray() {
    let mut hand = ViewBuilder::new();
    let land = hand.card(ZoneName::Hand, Side::YOU, "Island").slot;
    let first = hand.card(ZoneName::Hand, Side::YOU, "Counterspell").slot;
    let second = hand.card(ZoneName::Hand, Side::YOU, "Mana Drain").slot;
    let hand = hand.build();
    let mut table = Table::new(crate::test_data::data(), Window::default());
    table.apply(&hand);
    put_back(&mut table, vec![], vec![land, first, second], 0);
    let rests = table.zone_rests(&hand);
    table.let_go(&rests, (200, Some(1)), Curve::EASE_OUT);
    table.start_let_go(300);
    table.handed_over_tray(Vec::new());

    // The Island is played to the battlefield before the player opens another tray.
    // Its slot still belongs to the same card, but its earlier tray pose is obsolete.
    let mut battlefield = hand;
    let played = battlefield
        .objects
        .iter_mut()
        .find(|card| card.slot == land)
        .unwrap();
    played.zone = ZoneName::Battlefield;
    played.types = vec![CardType::Land];
    battlefield.battlefield.push(land);
    table.apply(&battlefield);
    let slot = usize::from(land.0);
    let rest = table.rest(slot).unwrap();
    assert_eq!(table.drawn_pose(slot, rest, 600), rest);

    put_back(&mut table, vec![], vec![first, second], 600);
    put_back(&mut table, vec![second], vec![first], 900);
    assert_eq!(table.drawn_pose(slot, rest, 900), rest);

    let rests = table.zone_rests(&battlefield);
    table.let_go(&rests, (200, Some(2)), Curve::EASE_OUT);
    assert!(table.letting_go(usize::from(first.0)).is_some());
    assert!(table.letting_go(slot).is_none());
    assert_eq!(table.drawn_pose(slot, rest, 1200), rest);
}

/// A copy created outside the game is in no zone, so nothing on the table places it, yet the offer
/// to cast it holds it up: its box in the tray stood empty. It is held up whether the view is put
/// up at once or at the end of a script, and hidden without the prompt.
#[test]
fn a_card_in_no_zone_is_drawn_only_while_a_prompt_holds_it_up() {
    let mut view = ViewBuilder::new();
    let copy = view
        .card(ZoneName::Nowhere, Side::YOU, "Shivan Dragon")
        .slot;
    let view = view.build();
    let slot = usize::from(copy.0);
    let mut table = Table::new(crate::test_data::data(), Window::default());
    table.apply(&view);
    let unheld = table.rest(slot);

    let held = Held {
        piles: vec![vec![copy]],
        rooms: vec![None],
        ..Held::default()
    };
    let shown = table.tray_poses(&held).cards[0].1;
    table.hold(Some(held));
    table.apply(&view);
    assert_ne!(unheld, Some(shown));
    assert_eq!(table.rest(slot), Some(shown));
    // What a script starts from has no place for it either.
    assert!(table.rests().get(copy).is_none());

    // A script places only what is in a zone, so its last scene has no rest for the copy.
    let mut arrived = table.objects_for(&view, Vec::new(), &Placement::default());
    table.swap_objects(&mut arrived);
    assert_eq!(table.rest(slot), Some(shown));
}

/// A scry's row reads from the library's bottom at the left to its top at the right, as
/// Arena's scry screen does: the bottom's cards, the library's back, then the top's cards,
/// the session's first-listed top card rightmost. A card let go lands on the side of the back
/// it is let go on, at its place in the row.
#[test]
fn a_scry_lays_its_piles_in_one_row_with_the_top_card_rightmost() {
    use game_table::table::{landing, tray_boxes};
    use glam::Vec2;
    use kit_ui::input::Size;

    let [kept, under, bottomed] = [ObjectId(1), ObjectId(2), ObjectId(3)];
    let held = Held {
        piles: vec![vec![bottomed], vec![kept, under]],
        rooms: vec![None, None],
        kind: TrayKind::Scry,
        ..Held::default()
    };
    let mut table = Table::new(crate::test_data::data(), Window::default());
    table.apply(&ViewBuilder::new().build());
    let poses = table.tray_poses(&held);
    let x = |card: ObjectId| {
        let (_, pose) = poses.cards.iter().find(|(slot, _)| *slot == card).unwrap();
        pose.position.x
    };
    let back = poses.library.last().expect("the library's back").position.x;
    assert!(
        x(bottomed) < back,
        "the bottom's card lies left of the library"
    );
    assert!(back < x(under), "the top's cards lie right of it");
    assert!(x(under) < x(kept), "the library's top card lies rightmost");

    let space = crate::reference().tray;
    let size = Size {
        width: 1600.0,
        height: 900.0,
    };
    let boxes = tray_boxes(&held, space, size);
    let [row] = boxes.as_slice() else {
        panic!("one box holds both piles: {boxes:?}");
    };
    let y = row.y + row.height / 2.0;
    let at = |fraction: f32, card| {
        landing(
            &held,
            space,
            size,
            Vec2::new(row.x + row.width * fraction, y),
            card,
        )
    };
    assert_eq!(
        at(0.01, kept),
        Some((0, 1)),
        "the left end: under the bottom's card"
    );
    assert_eq!(
        at(0.99, bottomed),
        Some((1, 0)),
        "the right end: the top card"
    );
    assert_eq!(
        at(0.99, under),
        Some((1, 0)),
        "moved over the top card, it is the top card"
    );
    assert_eq!(
        at(0.99, kept),
        Some((1, 1)),
        "let go where it lies, it stays"
    );
}

/// A scry of five on a phone holds up six things in one row, the five cards and the library's
/// back. However the cards are split, all six show a press target without scrolling.
#[test]
fn a_scry_of_five_shows_every_card_in_a_narrow_window() {
    use kit_ui::input::Size;

    let cards: Vec<ObjectId> = (0..5).map(ObjectId).collect();
    for (width, height) in [(375.0, 647.0), (393.0, 759.0), (430.0, 932.0)] {
        let window = Window {
            size: Size { width, height },
            scale: 3.0,
            ..Window::default()
        };
        let mut table = Table::new(crate::test_data::data(), window);
        table.apply(&ViewBuilder::new().build());
        for bottomed in 0..=cards.len() {
            let held = Held {
                piles: vec![cards[..bottomed].to_vec(), cards[bottomed..].to_vec()],
                rooms: vec![None, None],
                kind: TrayKind::Scry,
                ..Held::default()
            };
            let at = format!("{width} x {height} with {bottomed} on the bottom");
            let poses = table.tray_poses(&held);
            table.lift(held, poses, (0, 0), Curve::EASE_OUT, None);
            let view = table.tray_viewport(0);
            assert!(view.is_none(), "the row scrolls at {at}: {view:?}");
        }
    }
}

/// A desktop window may be resized much taller than it is wide, which leaves a stage too
/// narrow for both the tray's left margin and the stack's clearance on the right. At 1024 by
/// 1388 points and taller, those margins once left the surveil tray no width at all: both
/// piles' boxes were zero wide, so a card had nowhere to be let go. Each split of two cards
/// between the graveyard and the library keeps two separate boxes, each with a viewport a
/// press target across, whose drop point lands in that pile, at tall windows, at either side
/// of the width where the margins meet, and at the reference landscape window.
#[test]
fn a_surveil_keeps_both_drop_targets_in_a_tall_window() {
    use game_table::table::{landing, tray_boxes};
    use kit_ui::input::Size;

    let [first, second] = [ObjectId(0), ObjectId(1)];
    let splits = [
        (vec![first], vec![second]),
        (vec![first, second], vec![]),
        (vec![], vec![first, second]),
    ];
    for (width, height) in [
        (1024.0, 1440.0),
        (1024.0, 1388.0),
        (1024.0, 1387.0),
        (1024.0, 1200.0),
        (1600.0, 900.0),
    ] {
        let size = Size { width, height };
        let window = Window {
            size,
            scale: 2.0,
            ..Window::default()
        };
        let mut table = Table::new(crate::test_data::data(), window);
        table.apply(&ViewBuilder::new().build());
        let space = table.layout().tray;
        for (graveyard, library) in splits.clone() {
            let held = Held {
                piles: vec![graveyard, library],
                rooms: vec![None, None],
                kind: TrayKind::Surveil,
                ..Held::default()
            };
            let at = format!("{width} x {height}, {:?}", held.piles);
            let boxes = tray_boxes(&held, space, size);
            let [grave, deck] = boxes.as_slice() else {
                panic!("two boxes at {at}: {boxes:?}");
            };
            for area in [grave, deck] {
                assert!(
                    area.width >= space.grid_target && area.height >= space.grid_target,
                    "a box a press target across at {at}: {area:?}"
                );
                assert!(
                    area.x >= 0.0 && area.right() <= width,
                    "a box on screen at {at}: {area:?}"
                );
            }
            assert!(
                grave.right() <= deck.x,
                "the graveyard left of the library, apart, at {at}: {boxes:?}"
            );
            let poses = table.tray_poses(&held);
            table.lift(held.clone(), poses, (0, 200), Curve::EASE_OUT, None);
            for (pile, carried) in [(0, second), (1, first)] {
                let point = table
                    .tray_drop_point(pile)
                    .unwrap_or_else(|| panic!("a drop point for pile {pile} at {at}"));
                assert_eq!(
                    table.tray_landing(&held, point, carried).map(|(to, _)| to),
                    Some(pile),
                    "a card let go at pile {pile}'s drop point lands there at {at}"
                );
                assert_eq!(
                    landing(&held, space, size, point, carried).map(|(to, _)| to),
                    Some(pile),
                    "the drawn boxes agree with the input at {at}"
                );
            }
        }
    }
}

/// A dragged card's neighbours make room for it even when the place the drag started from
/// indexes a newer order than the one the tray holds, as after a drop whose reply arrived
/// before the tray's sort step: the carried card moves, and no other card slides under it.
#[test]
fn a_drag_preview_moves_the_carried_card_whatever_order_its_index_came_from() {
    let mut view = ViewBuilder::new();
    let cards: Vec<ObjectId> = ["Unsubstantiate", "Dandân", "Island"]
        .into_iter()
        .map(|name| view.card(ZoneName::Library, Side::YOU, name).slot)
        .collect();
    let view = view.build();
    let mut table = Table::new(crate::test_data::data(), Window::default());
    table.apply(&view);
    let held = Held {
        piles: vec![cards.clone()],
        rooms: vec![None],
        kind: TrayKind::SingleBox,
        ..Held::default()
    };
    let rest = table.tray_poses(&held);
    table.lift(held, rest.clone(), (0, 0), Curve::EASE_OUT, None);
    let pose_of = |table: &Table, card: ObjectId| {
        let slot = usize::from(card.0);
        let rest = table.rest(slot).unwrap();
        table.drawn_pose(slot, rest, 10_000)
    };
    let rest_of = |card: ObjectId| rest.cards.iter().find(|(c, _)| *c == card).unwrap().1;

    // The player carries the Island, first in a newer order, to the left end.
    let carried = usize::from(cards[2].0);
    table.preview_tray_order(Some((0, 0)), Some(carried), (0, 0), Curve::EASE_OUT);
    assert_eq!(
        pose_of(&table, cards[0]).position,
        rest_of(cards[1]).position
    );
    assert_eq!(
        pose_of(&table, cards[1]).position,
        rest_of(cards[2]).position
    );
}
