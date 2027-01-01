//! The pointer on the table (docs/vellum-3d.md, "Motion the pointer drives"): the card under the
//! mouse is hovered, and a hand card rises out of the fan under it and falls back when it leaves.

use app_client::Input;
use app_client::driver::{Duration, Page, Recording};
use glam::Vec2;
use kit_frame::frame::{Frame, Material, Role, StateBits};
use kit_probe::agent::checks::reachable;
use kit_probe::agent::fault::Context;
use kit_ui::input::{Insets, PointerPhase, Rect, Size};
use vellum_messages::Msg;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::prompt::{
    ButtonId, Pile, PlaceName, PromptButton, PromptView, Purpose, ShapeBody,
};
use vellum_protocol::protocol::{
    CardType, DecisionId, DecisionView, Kind, ObjectId, SessionId, Side, Status, Why, ZoneName,
};
use vellum_protocol::script::Act;
use vellum_protocol::testing::{self, ScriptBuilder, ViewBuilder, timing};

const WINDOW: Size = Size {
    width: 1600.0,
    height: 900.0,
};

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

/// A page that plays `views`, the first starting the table over, from the viewer's seat.
fn page(views: &[ViewBuilder]) -> Page {
    let messages = views
        .iter()
        .map(|view| FixtureMessage::game_update(&view.update()))
        .collect();
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        WINDOW,
    )
    .unwrap();
    page.still();
    page
}

/// The sample table, starting the table over.
fn sample() -> ViewBuilder {
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    view
}

/// The names of the cards drawn `hovered` in `frame`.
fn hovered(frame: &Frame) -> Vec<String> {
    frame
        .resolved
        .iter()
        .filter(|element| element.role == Role::Card && element.state.has(StateBits::HOVERED))
        .map(|element| frame.name(element.name).to_owned())
        .collect()
}

fn same(a: Rect, b: Rect) -> bool {
    [
        (a.x, b.x),
        (a.y, b.y),
        (a.width, b.width),
        (a.height, b.height),
    ]
    .iter()
    .all(|(a, b)| (a - b).abs() < 0.01)
}

#[test]
fn a_hovered_hand_card_rises_and_falls_back() {
    let card = "card \"Counterspell\"";
    let mut page = page(&[sample()]);
    let rest = page.find(card).rect();
    page.hover(card);
    assert!(page.find(card).states().has(StateBits::HOVERED));
    page.step(ms(100));
    let up = page.find(card).rect();
    assert!(
        up.bottom() < rest.bottom() - 10.0 && up.height > rest.height * 1.2,
        "raised to {up:?} from {rest:?}"
    );
    // Off the table's cards, above the battlefield.
    page.move_to(Vec2::new(WINDOW.width / 2.0, 4.0));
    assert!(!page.find(card).states().has(StateBits::HOVERED));
    page.step(ms(160));
    assert!(same(page.find(card).rect(), rest), "back in the fan");
}

#[test]
fn a_hovered_hand_card_paints_over_the_life_hud_until_it_lands() {
    let mut page = page(&[sample()]).with_scale(2.0);
    page.set_looking(true);
    let locator = "card \"Plains\" #6";
    let check = |frame: &Frame, lifted: bool| {
        use super::flat_layer::find;

        let card = frame
            .resolved
            .iter()
            .position(|node| node.role == Role::Card && node.id.0 == 6)
            .expect("Plains in hand");
        let orb = find(frame, Role::Region, "your orb");
        let total = find(frame, Role::Player, "You 20");
        let step = find(frame, Role::Icon, "Your draw");
        let card_draw = frame
            .owners
            .iter()
            .zip(&frame.draws)
            .position(|(&owner, draw)| {
                owner as usize == card && draw.material == Material::Card as u8
            })
            .expect("the hand card draws its face");
        assert_eq!(frame.opaque_layer_card(card_draw), lifted);

        for hud in [orb, total, step] {
            let node = &frame.resolved[hud];
            let name = frame.name(node.name);
            if lifted {
                let bounds =
                    kit_frame::frame::picking::Area::Quad(frame.resolved[card].corners, None);
                assert!(
                    bounds.contains(node.corners.iter().copied().sum::<Vec2>() * 0.25),
                    "the card overlaps {name}"
                );
            }
            let mut draws = frame
                .owners
                .iter()
                .enumerate()
                .filter(|&(_, &owner)| owner as usize == hud)
                .map(|(index, _)| index)
                .peekable();
            assert!(draws.peek().is_some(), "{name} draws records");
            assert!(
                draws.all(|draw| (card_draw > draw) == lifted),
                "wrong paint order for {name} and the hand card"
            );
        }
    };

    check(page.frame(), false);
    page.hover(locator);
    page.step(ms(60));
    check(page.frame(), true);
    page.step(ms(100));
    check(page.frame(), true);
    page.move_to(Vec2::new(WINDOW.width / 2.0, 4.0));
    page.step(ms(15));
    check(page.frame(), true);
    page.step(ms(160));
    check(page.frame(), false);
}

#[test]
fn a_rise_is_where_its_time_says_however_many_frames_were_drawn() {
    let card = "card \"Memory Lapse\"";
    let mut every = page(&[sample()]);
    let rest = every.find(card).rect();
    every.hover(card);
    every.step(ms(33));
    let mut none = page(&[sample()]);
    none.set_tick(ms(33));
    none.hover(card);
    none.step(ms(33));
    let (a, b) = (every.find(card).rect(), none.find(card).rect());
    assert!(same(a, b), "{a:?} drawn every tick, {b:?} drawn once");

    every.step(ms(67));
    let raised = every.find(card).rect();
    let share = (rest.y - a.y) / (rest.y - raised.y);
    // The web's cubic ease-out has covered 70% at 33 ms. The card's changing tilt
    // also moves its upper edge, so allow for the projected box's shape.
    assert!(
        (0.60..0.80).contains(&share),
        "lifted {share:.2} of the way"
    );
}

#[test]
fn sweeping_a_hand_hovers_each_card_once_in_order() {
    let names = [
        "Opt",
        "Ponder",
        "Preordain",
        "Brainstorm",
        "Counterspell",
        "Memory Lapse",
        "Mana Leak",
    ];
    let mut view = ViewBuilder::new();
    for name in names {
        view.card(ZoneName::Hand, Side::YOU, name);
    }
    view.script(ScriptBuilder::reset().build());
    let mut page = page(&[view]);
    let first = page.find("card \"Opt\"").rect();
    let last = page.find("card \"Mana Leak\"").rect();
    let middle = page.find("card \"Brainstorm\"").rect();
    let y = middle.y + middle.height / 2.0;
    let mut seen: Vec<String> = Vec::new();
    let steps = 120;
    for step in 0..=steps {
        let share = step as f32 / steps as f32;
        let x = (first.x - 10.0) + (last.right() + 10.0 - first.x + 10.0) * share;
        page.move_to(Vec2::new(x, y));
        page.step(ms(16));
        for name in hovered(page.frame()) {
            if seen.last() != Some(&name) {
                seen.push(name);
            }
        }
    }
    assert_eq!(seen, names);
}

#[test]
fn a_card_that_flies_under_a_still_pointer_is_hovered_when_it_lands() {
    let mut before = ViewBuilder::new();
    for name in ["Counterspell", "Memory Lapse"] {
        before.card(ZoneName::Hand, Side::YOU, name);
    }
    let land = before.card(ZoneName::Hand, Side::YOU, "Island");
    land.types = vec![CardType::Land];
    let slot = land.slot;
    before.script(ScriptBuilder::reset().build());

    let mut view = before.build();
    let object = view.objects.iter_mut().find(|o| o.slot == slot).unwrap();
    object.zone = ZoneName::Battlefield;
    let object = object.clone();
    let mut after = ViewBuilder::new();
    for object in &view.objects {
        let added = after.card(object.zone, Side::YOU, object.name.as_deref().unwrap());
        added.types.clone_from(&object.types);
    }
    let mut landed = after.clone();
    landed.script(ScriptBuilder::reset().build());
    let mut flight = ScriptBuilder::default()
        .beat([Act::Fly {
            from: ZoneName::Hand,
            why: Why::Play,
            object,
            at: None,
            item: None,
            origin: None,
        }])
        .build();
    flight.timing = vec![timing(300.0)];
    after.script(flight);

    // Where the land rests once it has landed.
    let target = page(&[landed]).find("card \"Island\"").rect().centre();
    let mut page = page(&[before, after]);
    page.move_to(target);
    assert!(!hovered(page.frame()).contains(&"Island".to_owned()));
    page.step(ms(410));
    assert!(
        page.find("card \"Island\"").states().has(StateBits::MOVING),
        "the land is in flight"
    );
    assert!(!hovered(page.frame()).contains(&"Island".to_owned()));
    page.still();
    assert_eq!(hovered(page.frame()), ["Island"]);
}

#[test]
fn a_touch_outside_the_hand_hovers_nothing() {
    let mut page = page(&[sample()]);
    let at = super::touch::on(page.frame(), "Serra Angel");
    for phase in [PointerPhase::Down, PointerPhase::Move] {
        page.give_input(super::touch::finger(1, phase, at));
        let frame = page.frame();
        assert!(
            frame
                .resolved
                .iter()
                .all(|element| !element.state.has(StateBits::HOVERED)),
            "a touch {phase:?} hovers nothing"
        );
    }
}

#[test]
fn the_viewers_cards_at_rest_are_interactive_and_judged_reachable() {
    let mut page = page(&[sample()]);
    let frame = page.frame().clone();
    let cards: Vec<&str> = frame
        .resolved
        .iter()
        .filter(|element| element.role == Role::Card && element.interactive)
        .map(|element| frame.name(element.name))
        .collect();
    // Two hands of three, the viewer's face up; five permanents a side; a spell on the stack.
    assert_eq!(cards.len(), 3 + 5 * 2 + 1, "{cards:?}");
    assert!(!cards.contains(&"Brainstorm"), "a graveyard is a pile");
    let context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: WINDOW,
        safe_area: Insets::default(),
        at: 0,
    };
    let faults = reachable(&frame, &context);
    assert!(faults.len() < cards.len(), "{faults:?}");
}

#[test]
fn a_raised_hand_card_leaves_its_neighbours_reachable() {
    let card = "card \"Memory Lapse\"";
    let mut page = page(&[sample()]);
    let context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: WINDOW,
        safe_area: Insets::default(),
        at: 0,
    };
    let at_rest = reachable(page.frame(), &context);
    page.hover(card);
    page.step(ms(100));
    let raised = reachable(page.frame(), &context);
    assert_eq!(raised.len(), at_rest.len(), "{raised:#?}");
}

fn prompt_decision(seq: u32, kind: Kind, prompt: PromptView) -> Status {
    Status::Deciding {
        decision: DecisionView {
            id: DecisionId {
                session: SessionId(1),
                seq,
            },
            kind,
            candidates: Vec::new(),
            prompt: Box::new(prompt),
            halt: false,
            pass_to: None,
            pass_on: None,
            resolving: None,
            resolving_above: 0,
            source: None,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            cancellable: false,
            acting_for: None,
            shortcuts: Vec::new(),
        },
    }
}

#[test]
fn a_hovered_hand_card_falls_back_when_order_cards_opens() {
    let mut builder = sample();
    let card = "card \"Counterspell\"";
    let mut page = page(&[builder.clone()]);
    let rest = page.find(card).rect();
    page.hover(card);
    page.step(ms(100));
    assert!(page.find(card).states().has(StateBits::HOVERED));
    let up = page.find(card).rect();
    assert!(
        up.height > rest.height * 1.2,
        "raised to {up:?} from {rest:?}"
    );

    let lib_a = builder.card(ZoneName::Library, Side::YOU, "Island").slot;
    let lib_b = builder.card(ZoneName::Library, Side::YOU, "Plains").slot;
    let mut order_view = builder.build();
    order_view.status = prompt_decision(
        2,
        Kind::ChooseObject,
        testing::prompt(
            Purpose::Arrange,
            "Order Cards",
            vec![PromptButton {
                id: ButtonId::Confirm,
                label: Msg::literal("Done"),
                caption: Msg::default(),
                enabled: true,
                primary: true,
                kind: vellum_protocol::prompt::ButtonKind::Other,
            }],
            ShapeBody::Split {
                piles: vec![
                    Pile {
                        label: Msg::literal("Top"),
                        place: Some(PlaceName::Top),
                        cards: Vec::new(),
                        exactly: None,
                        closed: true,
                        face_down: false,
                    },
                    Pile {
                        label: Msg::literal("Top"),
                        place: Some(PlaceName::Top),
                        cards: vec![lib_a, lib_b],
                        exactly: None,
                        closed: false,
                        face_down: false,
                    },
                ],
            },
        ),
    );
    page.give_input(Input::Update(Box::new(vellum_protocol::GameUpdate {
        session: SessionId(1),
        view: order_view,
    })));
    page.step(ms(200));
    assert!(!page.find(card).states().has(StateBits::HOVERED));
    assert!(
        same(page.find(card).rect(), rest),
        "returned to rest {rest:?}, got {:?}",
        page.find(card).rect()
    );
}

#[test]
fn a_hovered_hand_card_falls_back_when_choose_one_opens() {
    let card = "card \"Counterspell\"";
    let mut page = page(&[sample()]);
    let rest = page.find(card).rect();
    page.hover(card);
    page.step(ms(100));
    assert!(page.find(card).states().has(StateBits::HOVERED));
    let hand_slot = {
        let frame = page.frame();
        ObjectId(
            u16::try_from(
                frame
                    .resolved
                    .iter()
                    .find(|element| {
                        element.role == Role::Card && frame.name(element.name) == "Counterspell"
                    })
                    .expect("Counterspell in hand")
                    .id
                    .0,
            )
            .unwrap(),
        )
    };
    let mut mode_view = sample().build();
    mode_view.status = prompt_decision(
        3,
        Kind::Priority,
        testing::prompt(
            Purpose::Act,
            "Choose One",
            vec![
                PromptButton {
                    id: ButtonId::Option { index: 0 },
                    label: Msg::literal("Play Counterspell"),
                    caption: Msg::default(),
                    enabled: true,
                    primary: false,
                    kind: vellum_protocol::prompt::ButtonKind::Other,
                },
                PromptButton {
                    id: ButtonId::Decline,
                    label: Msg::literal("Cancel"),
                    caption: Msg::default(),
                    enabled: true,
                    primary: true,
                    kind: vellum_protocol::prompt::ButtonKind::Other,
                },
            ],
            ShapeBody::Mode {
                piles: Vec::new(),
                about: vec![hand_slot],
                selection: None,
                displays: Vec::new(),
            },
        ),
    );
    page.give_input(Input::Update(Box::new(vellum_protocol::GameUpdate {
        session: SessionId(1),
        view: mode_view,
    })));
    page.step(ms(200));
    assert!(!page.find(card).states().has(StateBits::HOVERED));
    assert!(
        same(page.find(card).rect(), rest),
        "returned to rest {rest:?}, got {:?}",
        page.find(card).rect()
    );
}

#[test]
fn shared_listing_overlaps_and_free_rects_match_standalone_reachable_with_lifted_card() {
    let card = "card \"Memory Lapse\"";
    let mut page = page(&[sample()]);
    page.hover(card);
    page.step(ms(100));
    let frame = page.frame().clone();
    assert!(!frame.lifted.is_empty(), "hovered hand card is lifted");

    let mut targets = Vec::new();
    let mut listing = kit_scene::targets::Listing::with_cache();
    page.client().focus_targets_into(&mut targets, &mut listing);
    assert!(!listing.cache_hit());
    assert!(listing.resting_overlaps(&frame).is_some());

    let mut context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: WINDOW,
        safe_area: Insets::default(),
        at: 100,
    };
    let mut scratch = kit_scene::hit::Scratch::default();
    let expected = reachable(&frame, &context);
    let reused = kit_probe::agent::checks::reachable_with(
        &frame,
        &context,
        listing.resting_overlaps(&frame),
        listing.resting_free_rects(&frame),
        &mut scratch,
    );
    assert_eq!(reused, expected);

    // Repeating on the same frame hits the listing cache and still preserves resting overlaps.
    page.client().focus_targets_into(&mut targets, &mut listing);
    assert!(listing.cache_hit());
    assert!(listing.resting_overlaps(&frame).is_some());
    let reused_cached = kit_probe::agent::checks::reachable_with(
        &frame,
        &context,
        listing.resting_overlaps(&frame),
        listing.resting_free_rects(&frame),
        &mut scratch,
    );
    assert_eq!(reused_cached, expected);

    // When target_points is large enough to produce Reachable faults, the shared path reports the
    // exact same faults and ordering as standalone reachable.
    context.checks.target_points = 500.0;
    let expected_faults = reachable(&frame, &context);
    assert!(
        !expected_faults.is_empty(),
        "oversized target triggers fault"
    );
    let reused_faults = kit_probe::agent::checks::reachable_with(
        &frame,
        &context,
        listing.resting_overlaps(&frame),
        listing.resting_free_rects(&frame),
        &mut scratch,
    );
    assert_eq!(reused_faults, expected_faults);
}

/// A card clicked in a pile's viewer may have several ways to use it. The choice among them lies
/// over the table, so the viewer closes and does not hide it.
#[test]
fn a_piles_viewer_closes_as_the_choice_of_a_cards_ways_opens() {
    let mut builder = sample();
    builder.card(ZoneName::Graveyard, Side::YOU, "Brainstorm");
    builder.card(ZoneName::Graveyard, Side::YOU, "Brainstorm");
    let card = builder
        .card(ZoneName::Graveyard, Side::YOU, "Counterspell")
        .slot;
    let mut page = page(std::slice::from_ref(&builder));
    let mut view = builder.build();
    view.status = prompt_decision(
        3,
        Kind::Priority,
        testing::prompt(
            Purpose::Act,
            "Choose One",
            vec![PromptButton {
                id: ButtonId::Decline,
                label: Msg::literal("Cancel"),
                caption: Msg::default(),
                enabled: true,
                primary: true,
                kind: vellum_protocol::prompt::ButtonKind::Other,
            }],
            ShapeBody::Mode {
                piles: Vec::new(),
                about: vec![card],
                selection: None,
                displays: Vec::new(),
            },
        ),
    );
    page.press("pile \"Your graveyard\"");
    page.step(ms(1000));
    page.find("list \"cards\"");
    page.give_input(Input::Update(Box::new(vellum_protocol::GameUpdate {
        session: SessionId(1),
        view,
    })));
    page.step(ms(1000));
    assert!(page.try_find("list \"cards\"").is_err());
    page.find("text \"Choose One\"");
}

#[test]
fn a_tapped_source_and_what_it_holds_are_outlined_together() {
    let mut view = sample();
    let held = view.card(ZoneName::Battlefield, Side::YOU, "Wetland Sambar");
    held.types = vec![CardType::Creature];
    let held = held.slot;
    let source = view.card(ZoneName::Battlefield, Side::YOU, "Rubinia Soulsinger");
    source.types = vec![CardType::Creature];
    source.tapped = true;
    source.holds = vec![held];
    let mut page = page(&[view]);
    let tied = |frame: &Frame| {
        frame
            .rings
            .iter()
            .filter(|ring| ring.name == "tied")
            .count()
    };
    assert_eq!(
        tied(page.frame()),
        0,
        "nothing marks a held permanent at rest"
    );

    for card in ["card \"Rubinia Soulsinger\"", "card \"Wetland Sambar\""] {
        page.hover(card);
        page.step(ms(500));
        let frame = page.frame();
        let mut lit = hovered(frame);
        lit.sort();
        assert_eq!(lit, ["Rubinia Soulsinger", "Wetland Sambar"], "{card}");
        assert_eq!(tied(frame), 1, "pointing at {card} outlines the other");
    }
}
