//! The pick of a craft's materials: permanents the player controls and cards in their graveyard,
//! in one prompt, answered by clicks alone.

use crate::play;

use play::{Play, cards};
use vellum_cards::names::{
    COUNTERSPELL, GRIZZLY_BEARS, HILL_GIANT, MIGRATING_KETRADON, MOUNTAIN, PLAINS, PYROCERATOPS,
    SAHEELIS_LATTICE, SWAMP, THRASHING_BRONTODON, TITHING_BLADE,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, ObjectId, Side, ZoneName};

const BASE: Scenario = Scenario::new("craft")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, &[PLAINS; 6]);

/// Three creatures, two of them alike, and no creature card in the graveyard.
const TABLE: Scenario = BASE
    .battlefield(
        P0,
        &[
            TITHING_BLADE,
            HILL_GIANT,
            HILL_GIANT,
            GRIZZLY_BEARS,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
        ],
    )
    .graveyard(P0, &[COUNTERSPELL]);

/// A creature, and a graveyard with a creature card under one that is no material.
const BOTH: Scenario = BASE
    .battlefield(
        P0,
        &[TITHING_BLADE, HILL_GIANT, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
    )
    .graveyard(P0, &[COUNTERSPELL, GRIZZLY_BEARS]);

/// Two creature cards and one that is no material, and no creature.
const GRAVEYARD: Scenario = BASE
    .battlefield(P0, &[TITHING_BLADE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
    .graveyard(P0, &[GRIZZLY_BEARS, COUNTERSPELL, HILL_GIANT]);

fn mine(play: &Play, name: &str, zone: ZoneName) -> Vec<ObjectId> {
    play.named(name, zone, Side::YOU)
}

/// Activates the one craft ability in `scenario` and stands at its choice of materials.
fn craft(scenario: &Scenario) -> Play {
    let mut play = Play::scenario(scenario);
    play.choose(|c| matches!(c, Candidate::Activate { ability: 1, .. }));
    assert!(
        play.decision().prompt.is(Purpose::ExileCost),
        "{}",
        play.prompt()
    );
    play
}

fn tray(play: &Play) -> Vec<ObjectId> {
    match &play.decision().prompt.body {
        ShapeBody::Pick { tray, .. } => tray.clone(),
        body => panic!("not a pick: {body:?}"),
    }
}

/// Picks `slot`, one of the cards named `name` in `zone`, and submits it, after which one of
/// them is in exile and the others are where they were.
fn exiles(mut play: Play, slot: ObjectId, name: &str, zone: ZoneName) {
    let lay = mine(&play, name, zone).len();
    let picked = play.on(slot).expect("the pick waits for its button");
    assert!(picked.contains(&format!("selected #{slot}")), "{picked}");
    assert!(picked.contains("confirm[Submit 1]*"), "{picked}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!(mine(&play, name, ZoneName::Exile).len(), 1, "{name}");
    assert_eq!(mine(&play, name, zone).len(), lay - 1, "{name}");
}

#[test]
fn every_permanent_is_picked_where_it_lies_one_of_two_alike_included() {
    let play = craft(&TABLE);
    let giants = mine(&play, HILL_GIANT, ZoneName::Battlefield);
    let bears = mine(&play, GRIZZLY_BEARS, ZoneName::Battlefield)[0];
    let all = [giants[0], giants[1], bears];
    assert_eq!(
        play.prompt(),
        format!(
            "pick exile-cost: Exile a creature.\n\
             picked 0 of 1\n\
             eligible {}\n\
             cancel[Cancel] confirm(Submit 0)\n",
            cards(&all),
        )
    );
    assert!(play.decision().prompt.about.is_empty(), "no pile to browse");
    for (slot, name) in [
        (giants[0], HILL_GIANT),
        (giants[1], HILL_GIANT),
        (bears, GRIZZLY_BEARS),
    ] {
        exiles(craft(&TABLE), slot, name, ZoneName::Battlefield);
    }
}

#[test]
fn a_permanent_and_a_graveyard_card_are_picked_in_one_prompt() {
    let mut play = craft(&BOTH);
    let giant = mine(&play, HILL_GIANT, ZoneName::Battlefield)[0];
    let bears = mine(&play, GRIZZLY_BEARS, ZoneName::Graveyard)[0];
    let counterspell = mine(&play, COUNTERSPELL, ZoneName::Graveyard)[0];
    let open = format!(
        "pick exile-cost: Exile a creature.\n\
         picked 0 of 1\n\
         eligible {}\n\
         cancel[Cancel] confirm(Submit 0)\n",
        cards(&[giant, bears]),
    );
    assert_eq!(play.prompt(), open);
    let top = play.view.players.you().graveyard.last().copied();
    assert_eq!(play.decision().prompt.about.first().copied(), top);
    assert_eq!(play.on(counterspell).as_deref(), Some(open.as_str()));
    // Another pick takes the place of the first, whichever zones the two lie in.
    play.on(giant);
    let changed = play.on(bears).unwrap();
    assert!(changed.contains(&format!("selected #{bears}")), "{changed}");
    assert!(changed.contains("picked 1 of 1"), "{changed}");
    exiles(craft(&BOTH), giant, HILL_GIANT, ZoneName::Battlefield);
    exiles(craft(&BOTH), bears, GRIZZLY_BEARS, ZoneName::Graveyard);
}

#[test]
fn graveyard_materials_alone_are_picked_in_a_browser_of_them() {
    let mut play = craft(&GRAVEYARD);
    let giant = mine(&play, HILL_GIANT, ZoneName::Graveyard)[0];
    let bears = mine(&play, GRIZZLY_BEARS, ZoneName::Graveyard)[0];
    let counterspell = mine(&play, COUNTERSPELL, ZoneName::Graveyard)[0];
    let open = play.prompt();
    assert!(
        open.starts_with("pick exile-cost: Choose Option\n"),
        "{open}"
    );
    let subtitle = &play.decision().prompt.subtitle;
    assert_eq!(crate::common::english(subtitle), "Exile a creature.");
    let materials: Vec<ObjectId> = (play.view.players.you().graveyard.iter().rev().copied())
        .filter(|slot| *slot != counterspell)
        .collect();
    assert_eq!(tray(&play), materials);
    assert_eq!(play.on(counterspell).as_deref(), Some(open.as_str()));
    exiles(craft(&GRAVEYARD), giant, HILL_GIANT, ZoneName::Graveyard);
    exiles(craft(&GRAVEYARD), bears, GRIZZLY_BEARS, ZoneName::Graveyard);
}

/// "Craft with one or more Dinosaurs" takes any number from both zones, and at least one.
#[test]
fn one_or_more_materials_are_picked_from_both_zones_and_counted() {
    const BOARD: &[&str] = &[
        SAHEELIS_LATTICE,
        THRASHING_BRONTODON,
        PYROCERATOPS,
        MOUNTAIN,
        MOUNTAIN,
        MOUNTAIN,
        MOUNTAIN,
        MOUNTAIN,
    ];
    let scenario = BASE
        .battlefield(P0, BOARD)
        .graveyard(P0, &[MIGRATING_KETRADON, COUNTERSPELL]);
    let mut play = craft(&scenario);
    let open = play.prompt();
    assert!(open.contains("Exile one or more Dinosaurs."), "{open}");
    assert!(open.contains("confirm(Submit 0)"), "{open}");
    assert!(!open.contains("decline"), "{open}");
    let brontodon = mine(&play, THRASHING_BRONTODON, ZoneName::Battlefield)[0];
    let ketradon = mine(&play, MIGRATING_KETRADON, ZoneName::Graveyard)[0];
    play.on(ketradon);
    let two = play.on(brontodon).unwrap();
    assert!(two.contains("confirm[Submit 2]*"), "{two}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    for name in [THRASHING_BRONTODON, MIGRATING_KETRADON] {
        assert_eq!(mine(&play, name, ZoneName::Exile).len(), 1, "{name}");
    }
    assert_eq!(mine(&play, PYROCERATOPS, ZoneName::Battlefield).len(), 1);
}
