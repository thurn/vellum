//! Matching a graveyard incarnation by how it arrived there this turn
//! ([`vellum_card::Filter::GraveArrival`], [`vellum_card::Governed::CastFromGraveyardForLife`]).
//!
//! [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007): "An object that moves from one
//! zone to another becomes a new object with no memory of, or relation to, its previous existence."
//! [CR 701.25a](https://yawgatog.com/resources/magic-rules/#R70125a): surveil puts chosen cards
//! into the graveyard and the rest on top.
//! [CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a): discard moves a card from a
//! player's hand to their graveyard.
//! [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): cost increases apply on top of
//! an alternative cost.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const EYE: &str = names::EYE_OF_DUSKMANTLE;
const GHOST: &str = names::GHOST_OF_RAMIREZ_DEPIETRO;
const DREAMTHIEF: &str = names::FAERIE_DREAMTHIEF;
const SCOUR: &str = names::TOME_SCOUR;
const RIP: &str = names::REST_IN_PEACE;
const DISENTOMB: &str = names::DISENTOMB;
const MIND_ROT: &str = names::MIND_ROT;
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

const fn casts_for_life(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

const fn may_cast_from_graveyard(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Graveyard,
        card,
        available,
    })
}

/// Eye of Duskmantle: play lands and cast spells surveilled into your graveyard this turn, paying
/// life equal to mana value instead of mana cost.
pub const EYE_SCENARIOS: &[Scenario] = &[
    // Surveiling a land lets you play it from the graveyard under normal land-play limits.
    Scenario::new("Eye of Duskmantle lets you play a surveilled land from your graveyard")
        .interaction(&[DREAMTHIEF])
        .battlefield(P0, &[EYE, SWAMP])
        .hand(P0, &[DREAMTHIEF])
        .library(P0, &[FOREST, MOUNTAIN])
        .actions(&[
            ME.casts(DREAMTHIEF),
            Resolve,
            Resolve,
            ME.picks_up_to(FOREST),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
            ME.has(Zone::Graveyard, FOREST, 0),
        ]),
    // Surveiling a spell lets you cast it by paying life equal to its mana value, and cost
    // increases (Thalia) still apply on top (CR 601.2f).
    Scenario::new("Eye of Duskmantle casts a surveilled spell for life with a tax still paid")
        .interaction(&[DREAMTHIEF, DIVINATION, THALIA])
        .battlefield(P0, &[EYE, SWAMP, ISLAND])
        .battlefield(P1, &[THALIA])
        .hand(P0, &[DREAMTHIEF])
        .library(P0, &[DIVINATION, MOUNTAIN, FOREST, SWAMP])
        .actions(&[
            ME.casts(DREAMTHIEF),
            Resolve,
            Resolve,
            ME.picks_up_to(DIVINATION),
            casts_for_life(DIVINATION),
            Resolve,
            ME.life(17),
            ME.tapped(ISLAND, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    // A card milled without surveil is not castable with Eye of Duskmantle.
    Scenario::new("Eye of Duskmantle does not allow casting a milled card")
        .interaction(&[SCOUR])
        .battlefield(P0, &[EYE, ISLAND])
        .hand(P0, &[SCOUR])
        .library(P0, &[BEARS, FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            may_cast_from_graveyard(ME, BEARS, false),
        ]),
    // A surveilled card replaced to exile by Rest in Peace is not tagged or castable.
    Scenario::new("Eye of Duskmantle does not allow casting a surveilled card exiled instead")
        .interaction(&[DREAMTHIEF, RIP])
        .battlefield(P0, &[EYE, SWAMP])
        .battlefield(P1, &[RIP])
        .hand(P0, &[DREAMTHIEF])
        .library(P0, &[BEARS, FOREST])
        .actions(&[
            ME.casts(DREAMTHIEF),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
        ]),
    // Leaving the graveyard and returning makes a new object (CR 400.7) that was not surveilled.
    Scenario::new("Eye of Duskmantle forgets a surveilled card that leaves and returns")
        .interaction(&[DREAMTHIEF, DISENTOMB, MIND_ROT])
        .battlefield(P0, &[EYE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[DREAMTHIEF, DISENTOMB, MIND_ROT])
        .library(P0, &[BEARS, FOREST])
        .actions(&[
            ME.casts(DREAMTHIEF),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.casts(DISENTOMB),
            Resolve,
            ME.casts(MIND_ROT),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            may_cast_from_graveyard(ME, BEARS, false),
        ]),
];

/// Target any qualifying graveyard card (discarded or from a library this turn) and return it to
/// its owner's hand.
pub const GHOST_SCENARIOS: &[Scenario] = &[
    // Targets an opponent's discarded card and returns it to its owner's (the opponent's) hand.
    Scenario::new(
        "Ghost of Ramirez DePietro returns an opponent's discarded card to its owner's hand",
    )
    .interaction(&[MIND_ROT])
    .battlefield(P0, &[GHOST, SWAMP, SWAMP, SWAMP])
    .hand(P0, &[MIND_ROT])
    .hand(P1, &[BEARS])
    .actions(&[
        ME.casts(MIND_ROT),
        ME.targets_player(THEM),
        Resolve,
        THEM.has(Zone::Graveyard, BEARS, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(GHOST),
        ME.target_count(1),
        Resolve,
        THEM.has(Zone::Hand, BEARS, 1),
        THEM.has(Zone::Graveyard, BEARS, 0),
    ]),
    // Targets a card milled from a library this turn and returns it to its owner's hand.
    Scenario::new("Ghost of Ramirez DePietro returns a card milled from a library this turn")
        .interaction(&[SCOUR])
        .battlefield(P0, &[GHOST, ISLAND])
        .hand(P0, &[SCOUR])
        .library(P0, &[BEARS, FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(ME),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GHOST),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
        ]),
    // Declining "up to one" leaves the qualifying card in the graveyard.
    Scenario::new("Ghost of Ramirez DePietro may choose zero targets")
        .interaction(&[SCOUR])
        .battlefield(P0, &[GHOST, ISLAND])
        .hand(P0, &[SCOUR])
        .library(P0, &[BEARS, FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(ME),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GHOST),
            ME.target_count(0),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // A creature that died from the battlefield this turn is not a legal target.
    Scenario::new(
        "Ghost of Ramirez DePietro cannot target a creature that died from the battlefield",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[GHOST, MOUNTAIN])
    .battlefield(P1, &[BEARS])
    .hand(P0, &[BOLT])
    .actions(&[
        ME.casts(BOLT),
        ME.targets(BEARS),
        Resolve,
        THEM.has(Zone::Graveyard, BEARS, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(GHOST),
        THEM.has(Zone::Graveyard, BEARS, 1),
    ]),
    // In a three-player game, dealing combat damage to P1 can return a card P2 discarded to P2's hand.
    Scenario::new("Ghost of Ramirez DePietro returns a third player's discarded card to its owner")
        .seats(3)
        .interaction(&[MIND_ROT])
        .battlefield(P0, &[GHOST, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MIND_ROT])
        .hand(P2, &[BEARS])
        .actions(&[
            ME.casts(MIND_ROT),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).has(Zone::Graveyard, BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GHOST),
            super::multiplayer::attacks(ME, Player(P1)),
            ME.target_count(1),
            Resolve,
            Player(P2).has(Zone::Hand, BEARS, 1),
            Player(P2).has(Zone::Graveyard, BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(EYE, EYE_SCENARIOS), (GHOST, GHOST_SCENARIOS)];
