//! The inspector: the card under the pointer at full size beside the table, as the web
//! interface's `InspectAt` places it (`ui/src/game/Inspector.tsx`), drawn flat from its face.

use app_client::driver::{Duration, Page, Recording};
use glam::Vec2;
use kit_frame::frame::{Material, Role, StateBits, TextureArray};
use kit_probe::agent::Rule;
use kit_ui::input::{AssetReady, FaceSize, Rect, Size};
use vellum_card_records::{TokenMakers, fixture_message};
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::protocol::{CardType, Facing, PowerToughness, Side, ZoneName};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const WINDOW: Size = Size {
    width: 1600.0,
    height: 900.0,
};

/// A table with no stack: lands and a creature on each side, cards in each hand.
pub(super) fn table() -> ViewBuilder {
    let mut view = ViewBuilder::new();
    for side in [Side::YOU, Side::OPPONENT] {
        for _ in 0..3 {
            view.card(ZoneName::Library, side, "Island");
        }
        view.card(ZoneName::Hand, side, "Counterspell");
        view.card(ZoneName::Hand, side, "Memory Lapse");
        for name in ["Island", "Plains", "Island"] {
            view.card(ZoneName::Battlefield, side, name).types = vec![CardType::Land];
        }
        view.card(ZoneName::Battlefield, side, "Serra Angel").types = vec![CardType::Creature];
        view.card(ZoneName::Battlefield, side, "Pacifism").types = vec![CardType::Enchantment];
    }
    view.script(ScriptBuilder::reset().build());
    view
}

/// A page that plays `view` from the viewer's seat, with the card records of its cards.
pub(super) fn page(view: &ViewBuilder) -> Page {
    page_sized(view, WINDOW)
}

/// [`page`] in a window of `size`.
pub(super) fn page_sized(view: &ViewBuilder, size: Size) -> Page {
    let mut messages = vec![FixtureMessage::game_update(&view.update())];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the view can be read");
    page.still();
    page
}

/// Hovers `card` and draws the frame after, in which the inspector follows the card the
/// pointer found.
pub(super) fn hover(page: &mut Page, card: &str) {
    page.hover(card);
    page.step(Duration::from_millis(16));
}

/// The inspector's box, if it is shown.
fn inspector(page: &mut Page) -> Option<Rect> {
    let frame = page.frame();
    frame
        .resolved
        .iter()
        .find(|element| {
            element.role == Role::Region && frame.name(element.name).ends_with(", inspected")
        })
        .map(kit_scene::hit::bounds)
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// The boxes of both players' life orbs.
fn orbs(page: &mut Page) -> Vec<Rect> {
    let frame = page.frame();
    frame
        .resolved
        .iter()
        .filter(|element| element.role == Role::Player)
        .map(kit_scene::hit::bounds)
        .collect()
}

fn centre_x(rect: Rect) -> f32 {
    rect.x + rect.width / 2.0
}

#[test]
fn a_hovered_card_shows_the_inspector_on_the_side_away_from_it_clear_of_the_orbs() {
    let mut page = page(&table());
    assert_eq!(inspector(&mut page), None);
    let orbs = orbs(&mut page);
    assert!(!orbs.is_empty(), "the table shows the life orbs");
    for card in ["card \"Serra Angel\" #8", "card \"Plains\" #6"] {
        let rest = page.find(card).rect();
        hover(&mut page, card);
        assert!(page.find(card).states().has(StateBits::HOVERED), "{card}");
        let shown = inspector(&mut page).unwrap_or_else(|| panic!("{card} is inspected"));
        let card_left = centre_x(rest) < WINDOW.width / 2.0;
        let inspector_left = centre_x(shown) < WINDOW.width / 2.0;
        assert_ne!(
            card_left, inspector_left,
            "{card} at {rest:?}, inspector {shown:?}"
        );
        assert!((shown.width - 330.0).abs() < 0.5, "{shown:?}");
        for orb in &orbs {
            assert!(
                !overlaps(shown, *orb),
                "{shown:?} covers the orb at {orb:?}"
            );
        }
        page.check();
        let duplicates: Vec<_> = (page.faults().into_iter())
            .filter(|fault| fault.rule == Rule::Duplicate)
            .collect();
        assert!(duplicates.is_empty(), "{duplicates:?}");
    }
}

#[test]
fn with_the_stack_holding_the_right_it_fits_between_the_orbs_and_the_stack() {
    let mut view = table();
    view.card(ZoneName::Stack, Side::OPPONENT, "Lightning Bolt");
    let mut page = page(&view);
    let orbs = orbs(&mut page);
    let stack = page.find("card \"Lightning Bolt\"").rect();
    hover(&mut page, "card \"Island\" #5");
    let shown = inspector(&mut page).expect("the Island is inspected");
    assert!(shown.width >= 230.0, "{shown:?}");
    for orb in &orbs {
        assert!(shown.x >= orb.right(), "{shown:?} right of the orb {orb:?}");
    }
    assert!(
        shown.right() <= stack.x,
        "{shown:?} left of the stack {stack:?}"
    );
}

#[test]
fn a_hand_card_rises_instead_and_the_card_under_the_inspector_stays_hovered() {
    let mut page = page(&table());
    hover(&mut page, "card \"Counterspell\" #3");
    assert_eq!(inspector(&mut page), None, "a hand card rises to be read");
    let card = "card \"Serra Angel\" #8";
    hover(&mut page, card);
    let shown = inspector(&mut page).expect("the angel is inspected");
    // A battlefield card that lies under the inspector stays hovered when the pointer is there.
    let under = ["card \"Serra Angel\" #18", "card \"Pacifism\" #19"]
        .into_iter()
        .find(|locator| overlaps(page.find(locator).rect(), shown));
    if let Some(under) = under {
        let rect = page.find(under).rect();
        let x = rect.x.max(shown.x) + 2.0;
        let y = rect.y.max(shown.y) + 2.0;
        page.move_to(Vec2::new(x, y));
        page.step(Duration::from_millis(16));
        assert!(page.find(under).states().has(StateBits::HOVERED), "{under}");
    }
}

#[test]
fn it_asks_for_one_full_size_face_at_a_time_and_draws_it_once_it_lands() {
    let mut page = page(&table());
    page.wanted_faces();
    let mut asked = Vec::new();
    for card in [
        "card \"Serra Angel\" #8",
        "card \"Plains\" #6",
        "card \"Serra Angel\" #8",
        "card \"Pacifism\" #9",
    ] {
        page.hover(card);
        let wanted = page.wanted_faces();
        assert!(wanted.len() <= 1, "{wanted:?}");
        asked.extend(wanted);
        page.step(Duration::from_millis(16));
        let wanted = page.wanted_faces();
        assert!(wanted.len() <= 1, "{wanted:?}");
        asked.extend(wanted);
    }
    // The angel is asked for once, though it was hovered twice.
    assert_eq!(asked.len(), 3, "{asked:?}");
    let pacifism = *asked.last().expect("the last card was asked for");
    let full = |page: &mut Page| {
        (page.frame().draws.iter()).any(|draw| {
            draw.material == Material::Card as u8 && draw.texture_array() == TextureArray::FullFaces
        })
    };
    assert!(
        !full(&mut page),
        "until it lands, it is drawn from its board-size face"
    );
    page.give_face(AssetReady::Face {
        face: pacifism,
        size: FaceSize::Full,
        layer: 5,
    });
    page.step(Duration::from_millis(16));
    assert!(full(&mut page), "drawn from its full-size face");
}

/// The table with `count` cards in the viewer's graveyard, of three names in turn.
fn graveyard(count: usize) -> ViewBuilder {
    let mut view = table();
    for index in 0..count {
        let name = ["Memory Lapse", "Counterspell", "Plains"][index % 3];
        view.card(ZoneName::Graveyard, Side::YOU, name);
    }
    view
}

const PILE: &str = "pile \"Your graveyard\"";

#[test]
fn escape_closes_the_viewer() {
    let mut page = page(&graveyard(3));
    page.press(PILE);
    page.step(Duration::from_millis(16));
    page.find("text \"3 cards\"");
    page.run("key Escape");
    page.step(Duration::from_millis(1000));
    assert!(page.try_find("list \"cards\"").is_err(), "Escape closed it");
}

/// The box of the element named `name` in `frame`, as its smallest and largest corner, or of
/// the focused element with `None`.
fn corners(frame: &kit_frame::frame::Frame, name: Option<&str>) -> Option<(Vec2, Vec2)> {
    let element = frame.resolved.iter().find(|element| match name {
        Some(name) => frame.name(element.name) == name,
        None => element.state.has(StateBits::FOCUSED),
    })?;
    let min = element.corners.into_iter().reduce(Vec2::min)?;
    let max = element.corners.into_iter().reduce(Vec2::max)?;
    Some((min, max))
}

#[test]
fn tab_keeps_the_focus_inside_the_open_viewer() {
    let mut page = page(&graveyard(3));
    page.press(PILE);
    page.step(Duration::from_millis(1000));
    let (low, high) = corners(page.frame(), Some("viewer")).expect("the viewer is open");
    for _ in 0..4 {
        page.run("key Tab");
        page.step(Duration::from_millis(16));
        let (min, max) = corners(page.frame(), None).expect("Tab focused an element");
        assert!(
            min.cmpge(low - 0.5).all() && max.cmple(high + 0.5).all(),
            "the focus left the viewer: {min} {max} outside {low} {high}"
        );
    }
}

#[test]
fn the_revealed_pill_stands_over_the_revealed_pile_and_its_cross_puts_it_away() {
    use kit_frame::frame::REVEALED_FACE;
    use vellum_protocol::script::Act;
    use vellum_protocol::testing::timing;

    let mut view = table();
    let shown = view
        .card(ZoneName::Hand, Side::YOU, "Lightning Bolt")
        .clone();
    let start = view.update();
    let mut script = ScriptBuilder::default();
    script.beat([Act::Showcase {
        object: shown.clone(),
    }]);
    let mut after = start.clone();
    after.view.script = Some(vellum_protocol::testing::script(
        None,
        script.build().beats,
        vec![timing(300.0)],
    ));
    let messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&after),
    ];
    let mut messages = messages;
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        WINDOW,
    )
    .expect("the view can be read");
    page.still();
    page.step(Duration::from_millis(1000));
    let face = REVEALED_FACE + u32::from(shown.slot.0);
    let faces = (page.frame().resolved.iter())
        .find(|element| element.id.0 == face)
        .map(kit_scene::hit::bounds)
        .expect("the face lies in the Revealed Cards pile");
    let pill = page.find("button \"Revealed Cards\"").rect();
    assert!(
        pill.bottom() <= faces.y && (pill.x - faces.x).abs() < 20.0,
        "the pill {pill:?} stands over the pile {faces:?}"
    );
    page.press("button \"Revealed Cards\"");
    page.step(Duration::from_millis(16));
    page.find(&format!("region \"Lightning Bolt #{}\"", shown.slot.0));
    page.press("button \"Done\"");
    page.step(Duration::from_millis(16));
    assert!(
        page.try_find(&format!("region \"Lightning Bolt #{}\"", shown.slot.0))
            .is_err()
    );
    page.press("button \"Dismiss\"");
    page.step(Duration::from_millis(16));
    assert!(page.try_find("button \"Revealed Cards\"").is_err());
    assert!(
        !(page.frame().resolved.iter()).any(|element| element.id.0 == face),
        "the pile is put away"
    );
}

// Generic interface checks verify layout and reachability, but cannot assert the exact wording of
// an exiled card's inspector lines or the ordering of hand, graveyard-castable, and exile-castable
// cards in the hand fan.
#[test]
fn exiled_card_inspector_shows_turn_and_duration_and_hand_orders_castable_zones() {
    use vellum_protocol::protocol::{CastDuration, ExileCastKind};

    let mut view = table();
    let gy = view.card(ZoneName::Graveyard, Side::YOU, "Thirst for Discovery");
    gy.castable_from_graveyard = true;
    let exiled = view.card(ZoneName::Exile, Side::OPPONENT, "Portable Hole");
    exiled.castable_from_exile = true;
    exiled.exile_permission = Some(CastDuration::EndOfTurn);
    let later = view.card(ZoneName::Exile, Side::YOU, "Quantum Riddler");
    later.castable_from_exile_later = true;
    let airbent = view.card(ZoneName::Exile, Side::YOU, "Delver of Secrets");
    airbent.castable_from_exile = true;
    airbent.exile_cast_kind = Some(ExileCastKind::Airbend);
    let plotted = view.card(ZoneName::Exile, Side::YOU, "Goblin Guide");
    plotted.castable_from_exile_later = true;
    plotted.entered_exile_this_turn = true;
    plotted.exile_cast_kind = Some(ExileCastKind::Plot);
    let theirs = view.card(ZoneName::Exile, Side::YOU, "Lightning Bolt");
    theirs.entered_exile_this_turn = true;
    theirs.exile_permission = Some(CastDuration::EndOfTurn);
    let land = view.card(ZoneName::Exile, Side::OPPONENT, "Mountain");
    land.opponent_exile_player = Some(Side::OPPONENT);
    land.exile_permission = Some(CastDuration::EndOfTurn);
    land.entered_exile_this_turn = true;
    let adventure = view.card(ZoneName::Exile, Side::OPPONENT, "Brazen Borrower");
    adventure.opponent_exile_player = Some(Side::OPPONENT);
    adventure.exile_cast_kind = Some(ExileCastKind::Adventure);

    let mut page = page(&view);
    // A card on the opponent's adventure lies in the opponent's hand row, not on their pile.
    let tree = page.tree();
    assert!(
        (tree.lines())
            .any(|line| line.contains("card \"Brazen Borrower\"") && line.contains("hand.theirs")),
        "{tree}"
    );
    // Real hand cards come first, then graveyard-castable, then exile-castable.
    let hand_x = page.find("card \"Memory Lapse\"").rect().x;
    let gy_x = page.find("card \"Thirst for Discovery\"").rect().x;
    let exile_x = page.find("card \"Portable Hole\"").rect().x;
    let later_x = page.find("card \"Quantum Riddler\"").rect().x;
    assert!(
        hand_x < gy_x && gy_x < exile_x,
        "hand ({hand_x}) < graveyard ({gy_x}) < exile ({exile_x})"
    );
    assert!(later_x > gy_x, "the later permission is in the hand fan");

    hover(&mut page, "card \"Portable Hole\"");
    page.find("text \"May Play Until End of Turn\"");
    assert!(inspector(&mut page).is_none());
    hover(&mut page, "card \"Delver of Secrets\"");
    page.find("region \"Airbend\"");
    assert!(inspector(&mut page).is_none());
    hover(&mut page, "card \"Goblin Guide\"");
    page.find("region \"Plotted\"");
    page.find("text \"Entered Exile this turn.\"");
    assert!(inspector(&mut page).is_none());

    // The opponent's public land stays in their row and opens a full inspector here.
    hover(&mut page, "card \"Mountain\"");
    assert!(inspector(&mut page).is_some());
    page.find("text \"Entered Exile this turn.\"");
    page.find("text \"May Play Until End of Turn\"");

    // An exiled card that the opponent may cast stays on the exile pile; opening the exile
    // browser and hovering it shows Arena's turn and duration lines in the inspector.
    page.press("pile \"Your exile\"");
    page.still();
    hover(&mut page, "card \"Lightning Bolt\"");
    page.find("text \"Entered Exile this turn.\"");
    page.find("text \"May Play Until End of Turn\"");
}

// Layout checks cannot tell whether tapping a public card shows its permission or submits a play.
#[test]
fn tapping_an_opponents_exiled_land_inspects_it_without_sending_a_play() {
    use crate::common::MS;
    use crate::touch::{clicks, client_in, inspected, on, tap};
    use vellum_protocol::protocol::CastDuration;

    let mut view = table();
    let land = view.card(ZoneName::Exile, Side::OPPONENT, "Mountain");
    land.opponent_exile_player = Some(Side::OPPONENT);
    land.exile_permission = Some(CastDuration::EndOfTurn);
    let size = Size {
        width: 393.0,
        height: 759.0,
    };
    let mut client = client_in(view.update(), size, kit_ui::input::Insets::default());
    let at = on(client.frame(16 * MS), "Mountain");
    tap(&mut client, 1, at);
    client.frame(32 * MS);
    let shown = client.frame(48 * MS);
    assert_eq!(inspected(shown).as_deref(), Some("Mountain"));
    assert!(
        shown
            .resolved
            .iter()
            .any(|e| shown.name(e.name) == "May Play Until End of Turn")
    );
    assert!(clicks(&mut client).is_empty());
}

/// The generic checks see that the tip fits, not what it says.
#[test]
fn a_raised_mayhem_card_explains_its_cost() {
    let mut view = table();
    let card = view.card(ZoneName::Graveyard, Side::YOU, "Thirst for Discovery");
    card.castable_from_graveyard = true;
    card.cost = Some("{1}{U}".to_owned());
    let mut page = page(&view);
    hover(&mut page, "card \"Thirst for Discovery\"");
    page.find("region \"Mayhem {1}{U}\"");
    assert!(inspector(&mut page).is_none());
}

/// The player who controls a face-down creature reads the card behind it, with what disguise does,
/// and the other player reads what everyone knows of it
/// ([CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)).
#[test]
fn a_face_down_card_is_read_by_its_controller_alone() {
    let mut view = table();
    let mut face_down = |side, known: bool| {
        let card = view.card(ZoneName::Battlefield, side, "Unyielding Gatekeeper");
        card.types = vec![CardType::Creature];
        card.facing = Facing::Down;
        card.ward = Some("Ward {2}".to_owned());
        if !known {
            card.name = None;
        }
        card.slot
    };
    let (mine, theirs) = (face_down(Side::YOU, true), face_down(Side::OPPONENT, false));
    let mut page = page(&view);
    hover(&mut page, &format!("card #{}", mine.0));
    page.find("region \"Unyielding Gatekeeper, inspected\"");
    page.find("text \"Disguise\"");
    hover(&mut page, &format!("card #{}", theirs.0));
    page.find("region \"Face Down Card, inspected\"");
    assert!(page.try_find("text \"Disguise\"").is_err());
}

/// The face of an opponent's face-down card says what the effect that put it there made it.
#[test]
fn a_face_down_five_five_artifact_creature_is_read_as_one() {
    let mut view = table();
    let card = view.card(
        ZoneName::Battlefield,
        Side::OPPONENT,
        "Unyielding Gatekeeper",
    );
    card.name = None;
    card.types = vec![CardType::Artifact, CardType::Creature];
    card.facing = Facing::Down;
    card.pt = Some(PowerToughness {
        power: 5,
        toughness: 5,
    });
    card.copy_pt = Some([5, 5]);
    let slot = card.slot;
    let object = card.clone();
    let mut page = page(&view);
    hover(&mut page, &format!("card #{}", slot.0));
    page.find("region \"Face Down Card, inspected\"");
    let faces = page.faces();
    let face = faces.find_object(&object).and_then(|face| faces.get(face));
    let text = &face.expect("a listed face").text;
    assert_eq!(text.type_line, "Artifact Creature");
    assert_eq!(text.power.as_deref(), Some("5"));
}

#[test]
fn opening_the_game_log_hides_the_inspector_so_the_log_stays_reachable() {
    let mut update = table().update();
    update.view.events = vec![vellum_protocol::protocol::GameEvent::LifeGain {
        player: Side::YOU,
        amount: 2,
    }];
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        WINDOW,
    )
    .expect("the view can be read");
    page.still();
    page.press("button \"Show log\"");
    page.find("list \"Game log\"");
    hover(&mut page, "card \"Serra Angel\" #8");
    assert_eq!(inspector(&mut page), None);
    let data = crate::test_data::data();
    let context = kit_probe::agent::Context {
        size_class: crate::REGULAR,
        audit: data.audit,
        checks: data.profiles.for_size_class(crate::REGULAR).checks,
        size: WINDOW,
        safe_area: kit_ui::input::Insets::default(),
        at: 0,
    };
    let faults = kit_probe::agent::checks::reachable(page.frame(), &context);
    assert!(faults.is_empty(), "{faults:?}");

    page.press("button \"Hide log\"");
    hover(&mut page, "card \"Serra Angel\" #8");
    assert!(inspector(&mut page).is_some());
}

#[test]
fn a_card_with_long_rules_text_keeps_its_inspector_inside_the_window() {
    let mut view = table();
    view.card(ZoneName::Battlefield, Side::YOU, "Mystic Sanctuary")
        .types = vec![CardType::Land];
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut messages = vec![FixtureMessage::game_update(&view.update())];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the view can be read");
    page.still();
    hover(&mut page, "card \"Mystic Sanctuary\"");
    let shown = inspector(&mut page).expect("Mystic Sanctuary is inspected");
    assert!(
        shown.y >= 0.0 && shown.bottom() <= size.height,
        "inspector {shown:?} reaches outside 1440x900"
    );
    page.check();
    let text_fits: Vec<_> = (page.faults().into_iter())
        .filter(|fault| fault.rule == Rule::TextFits)
        .collect();
    assert!(text_fits.is_empty(), "{text_fits:?}");
}

#[test]
fn inspected_card_with_long_ability_text_clears_the_next_button() {
    use vellum_messages::Msg;
    use vellum_protocol::DecisionId;
    use vellum_protocol::prompt::{ButtonId, ButtonKind, PromptButton, Purpose};
    use vellum_protocol::protocol::{DecisionView, Kind, PassTo, Status, Step};
    use vellum_protocol::testing;

    let mut view = ViewBuilder::new();
    let fengraf = view.card(ZoneName::Battlefield, Side::YOU, "Haunted Fengraf");
    fengraf.types = vec![CardType::Land];
    fengraf.text = Some(
        "{3}, {T}, Sacrifice this land: Return a creature card at random from your graveyard to your hand."
            .to_owned(),
    );
    view.card(ZoneName::Battlefield, Side::YOU, "Island").types = vec![CardType::Land];
    view.script(ScriptBuilder::reset().build());

    let mut update = view.update();
    let mut prompt = testing::prompt(
        Purpose::Priority,
        "",
        vec![PromptButton {
            id: ButtonId::Decline,
            label: Msg::literal("Next"),
            caption: Msg::literal("To Main 2"),
            enabled: true,
            primary: true,
            kind: ButtonKind::Other,
        }],
        testing::one_pick(),
    );
    prompt.words.decline = Msg::literal("Pass");
    update.view.status = Status::Deciding {
        decision: DecisionView {
            id: DecisionId {
                session: vellum_protocol::SessionId(1),
                seq: 1,
            },
            kind: Kind::Priority,
            candidates: Vec::new(),
            resolving: None,
            resolving_above: 0,
            prompt: Box::new(prompt),
            pass_to: Some(PassTo::Step {
                step: Step::PostcombatMain,
            }),
            pass_on: None,
            source: None,
            halt: false,
            cancellable: false,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    };

    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the view can be read");
    page.still();
    hover(&mut page, "card \"Haunted Fengraf\"");
    page.check();
    let text_overlaps: Vec<_> = (page.faults().into_iter())
        .filter(|fault| fault.rule == Rule::TextOverlap)
        .collect();
    assert!(text_overlaps.is_empty(), "{text_overlaps:?}");
}

fn choose_permanent_decision(
    slot: vellum_protocol::protocol::ObjectId,
) -> vellum_protocol::protocol::Status {
    use vellum_messages::Msg;
    use vellum_protocol::DecisionId;
    use vellum_protocol::prompt::{ButtonId, ButtonKind, PromptButton, Purpose};
    use vellum_protocol::protocol::{Candidate, CandidateView, DecisionView, Kind, Status};
    use vellum_protocol::testing;

    let prompt = testing::prompt(
        Purpose::Choose,
        "Sacrifice a permanent.",
        vec![PromptButton {
            id: ButtonId::Confirm,
            label: Msg::literal("Submit 0"),
            caption: Msg::literal(""),
            enabled: false,
            primary: true,
            kind: ButtonKind::Other,
        }],
        testing::one_pick(),
    );
    Status::Deciding {
        decision: DecisionView {
            id: DecisionId {
                session: vellum_protocol::SessionId(1),
                seq: 1,
            },
            kind: Kind::Target,
            candidates: vec![CandidateView {
                label: Msg::literal("Glacial Chasm"),
                option: Candidate::Object { slot },
                payments: Vec::new(),
                blocks: Vec::new(),
                nth: None,
                text: None,
                targets: Vec::new(),
            }],
            resolving: None,
            resolving_above: 0,
            prompt: Box::new(prompt),
            pass_to: None,
            pass_on: None,
            source: None,
            halt: false,
            cancellable: false,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    }
}

#[test]
fn tall_inspector_clears_revealed_cards_over_targets() {
    use vellum_protocol::protocol::StackItem;
    use vellum_protocol::script::Act;
    use vellum_protocol::testing::{self, timing};

    let mut view = ViewBuilder::new();
    let saga = view.card(ZoneName::Battlefield, Side::OPPONENT, "Urza's Saga");
    saga.types = vec![CardType::Enchantment, CardType::Land];
    saga.text = Some(
        "(As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)\n\
         I — This land gains \"{T}: Add {C}.\"\n\
         II — This land gains \"{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'\"\n\
         III — Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle."
            .to_owned(),
    );
    let chasm = view.card(ZoneName::Battlefield, Side::YOU, "Glacial Chasm");
    chasm.types = vec![CardType::Land];
    let chasm_slot = chasm.slot;
    let shown = view
        .card(ZoneName::Graveyard, Side::OPPONENT, "Boseiju, Who Endures")
        .clone();

    let start = view.update();
    let mut script = ScriptBuilder::default();
    script.beat([Act::Showcase { object: shown }]);
    let mut after = start.clone();
    after.view.script = Some(testing::script(
        None,
        script.build().beats,
        vec![timing(300.0)],
    ));
    after.view.stack.push(StackItem::Ability {
        door: None,
        source: Some(chasm_slot),
        ability: 0,
        granted: false,
        name: "Glacial Chasm".to_owned(),
        triggered: true,
        taps_to_pay: None,
        chapter: None,
        chapters: None,
        crew: None,
        station: false,
        speed: None,
        party: None,
        related_object: None,
        cycling: false,
        firebending: false,
        nth: 0,
        text: None,
        title: None,
        controller: Side::YOU,
        targets: Vec::new(),
        x: Some(0),
        count: 1,
    });
    after.view.status = choose_permanent_decision(chasm_slot);

    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&after),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the view can be read");
    page.still();
    page.step(Duration::from_millis(1000));
    hover(&mut page, "card \"Urza's Saga\"");
    page.check();
    let faults = page.faults();
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn the_inspector_clears_mana_on_the_first_frame_back_from_the_menu() {
    use app_client::settings::FontScale;
    use app_screens::screens::game_menu::Message;
    use kit_ui::element::Action;
    use vellum_protocol::protocol::{Counter, CounterView};

    let mut view = ViewBuilder::new();
    view.script(ScriptBuilder::reset().build());
    let card = view.card(
        ZoneName::Battlefield,
        Side::OPPONENT,
        "Tamiyo, Seasoned Scholar",
    );
    card.types = vec![CardType::Planeswalker];
    card.other_face = Some("Tamiyo, Inquisitive Student".to_owned());
    card.transformed = true;
    card.counters = [
        Counter::Charge,
        Counter::Stun,
        Counter::Lore,
        Counter::Shield,
        Counter::Loyalty,
    ]
    .map(|kind| CounterView { kind, count: 1 })
    .to_vec();
    let mut update = view.update();
    update.view.players.you_mut().mana.white = 1;
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the view can be read")
    .with_font_scale(FontScale::Percent150);
    page.still();
    hover(&mut page, "card \"Tamiyo, Seasoned Scholar\"");
    page.find("text \"1 Loyalty Counter\"");

    page.client_mut().dispatch(&Action::new(Message::Open));
    page.step(Duration::from_millis(500));
    assert!(page.try_find("text \"{W}1\"").is_err());
    page.client_mut().dispatch(&Action::new(Message::Close));
    // The story player settles the view before checking it. Read the first native frame
    // after the menu closes, when the inspector and mana pool can return together.
    let frame = page.client_mut().frame(1_000_000_000);
    let box_of = |name| {
        frame
            .resolved
            .iter()
            .find(|element| element.role == Role::Text && frame.name(element.name) == name)
            .map(kit_scene::hit::bounds)
    };
    let pool = box_of("{W}1").expect("the mana pool returns with the table");
    assert!(!box_of("1 Loyalty Counter").is_some_and(|label| overlaps(pool, label)));
    let frame = page.client_mut().frame(1_000_000_000);
    assert!(
        frame
            .resolved
            .iter()
            .any(|element| frame.name(element.name) == "1 Loyalty Counter")
    );
}

#[test]
fn inspecting_stack_spells_shows_declared_x_including_zero_and_omits_non_x() {
    use vellum_protocol::protocol::StackItem;

    let mut view = ViewBuilder::new();
    view.script(ScriptBuilder::reset().build());
    let forth_two = view
        .card(ZoneName::Stack, Side::OPPONENT, "Forth Eorlingas!")
        .slot;
    let forth_zero = view
        .card(ZoneName::Stack, Side::OPPONENT, "Forth Eorlingas!")
        .slot;
    let bolt = view
        .card(ZoneName::Stack, Side::OPPONENT, "Lightning Bolt")
        .slot;
    let mut update = view.update();
    update.view.stack = vec![
        StackItem::Spell {
            slot: forth_two,
            targets: Vec::new(),
            x: Some(2),
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        },
        StackItem::Spell {
            slot: forth_zero,
            targets: Vec::new(),
            x: Some(0),
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        },
        StackItem::Spell {
            slot: bolt,
            targets: Vec::new(),
            x: Some(0),
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        },
    ];
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the view can be read");
    page.still();

    hover(&mut page, &format!("card #{}", forth_two.0));
    page.find("text \"X = 2\"");

    hover(&mut page, &format!("card #{}", forth_zero.0));
    page.find("text \"X = 0\"");

    hover(&mut page, &format!("card #{}", bolt.0));
    assert!(page.try_find("text \"X = 0\"").is_err());
}
