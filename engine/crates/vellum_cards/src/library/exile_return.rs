//! Spells that are exiled as they resolve and return to their owner's hand at the next end step.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to};

use crate::names;

/// "Whenever you cast an instant or sorcery spell that targets a creature you control, exile that
/// card instead of putting it into your graveyard as it resolves. If you do, return it to your hand
/// at the beginning of the next end step."
const FEATHER: &str = names::FEATHER_THE_REDEEMED;
/// {W}: target creature gets +1/+0. Draw a card.
const STRIKE: &str = names::DEFIANT_STRIKE;
/// Flashback {4}{R}, a red sorcery that deals 2 damage to any target.
const FIREBOLT: &str = names::FIREBOLT;
const UNSUMMON: &str = names::UNSUMMON;
const COUNTER: &str = names::COUNTERSPELL;
/// {1}{G}, a 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// Feather and a creature to target, both tapped so that nothing asks whether they attack, the
/// Plains that pays for Defiant Strike, and an Island for the opponent's blue instant.
const WITH_STRIKE: Scenario = Scenario::setup()
    .interaction(&[STRIKE])
    .permanents(
        P0,
        &[
            Permanent::new(FEATHER).tapped(),
            Permanent::new(BEARS).tapped(),
            Permanent::new(PLAINS),
        ],
    )
    .hand(P0, &[STRIKE])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

/// {4}{R} for Firebolt's flashback.
const WITH_FLASHBACK: Scenario = Scenario::setup()
    .interaction(&[FIREBOLT])
    .permanents(
        P0,
        &[
            Permanent::new(FEATHER).tapped(),
            Permanent::new(MOUNTAIN),
            Permanent::new(MOUNTAIN),
            Permanent::new(MOUNTAIN),
            Permanent::new(MOUNTAIN),
            Permanent::new(MOUNTAIN),
        ],
    )
    .graveyard(P0, &[FIREBOLT])
    .hand(P0, &[ISLAND])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

const CAST_FLASHBACK: Action = Action::Cast {
    player: P0,
    card: FIREBOLT,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

pub(crate) const SCENARIOS: &[Scenario] = &[
    WITH_STRIKE
        .titled("Feather exiles a spell aimed at your creature and returns it at the end step")
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, STRIKE, 1),
            ME.has(Zone::Hand, STRIKE, 0),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Hand, STRIKE, 1),
            ME.has(Zone::Exile, STRIKE, 0),
        ]),
    // "If Feather is still on the battlefield as you finish casting" the spell, "both take effect
    // even if Feather leaves the battlefield after this point."
    WITH_STRIKE
        .titled("Feather returns the spell after leaving the battlefield")
        .interaction(&[STRIKE, UNSUMMON])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(UNSUMMON),
            THEM.targets(FEATHER),
            ME.has(Zone::Hand, FEATHER, 1),
            Resolve,
            ME.has(Zone::Exile, STRIKE, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Hand, STRIKE, 1),
        ]),
    WITH_STRIKE
        .titled("Feather cannot return a spell whose only target left")
        .interaction(&[STRIKE, UNSUMMON])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, STRIKE, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Graveyard, STRIKE, 1),
        ]),
    WITH_STRIKE
        .titled("a countered spell is not returned by Feather")
        .interaction(&[STRIKE])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, STRIKE, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Graveyard, STRIKE, 1),
        ]),
    Scenario::new("Feather leaves a spell aimed at an opposing creature in the graveyard")
        .interaction(&[STRIKE])
        .permanents(
            P0,
            &[Permanent::new(FEATHER).tapped(), Permanent::new(PLAINS)],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[STRIKE])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, STRIKE, 1),
        ]),
    // CR 616.1: the controller chooses which of the two replacements applies.
    WITH_FLASHBACK
        .titled("Feather returns a flashed back spell if its controller chooses that")
        .actions(&[
            CAST_FLASHBACK,
            ME.targets(FEATHER),
            Resolve,
            Resolve,
            ME.picks(FEATHER),
            ME.has(Zone::Exile, FIREBOLT, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Hand, FIREBOLT, 1),
        ]),
    WITH_FLASHBACK
        .titled("a flashed back spell stays exiled if its controller chooses flashback")
        .actions(&[
            CAST_FLASHBACK,
            ME.targets(FEATHER),
            Resolve,
            Resolve,
            ME.picks(FIREBOLT),
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Exile, FIREBOLT, 1),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(names::FEATHER_THE_REDEEMED, SCENARIOS)];
