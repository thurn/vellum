//! The cards a player discarded this turn, found in their graveyard
//! ([`vellum_card::Filter::DiscardedByYouThisTurn`]), and whether a player cast another spell with
//! the name of the one that asks ([`vellum_card::Condition::CastAnotherOfThisName`]).

use vellum_card::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, wins};

use crate::{names, props};

const SHADOW: &str = names::SHADOW_OF_THE_GRAVE;
const APPROACH: &str = names::APPROACH_OF_THE_SECOND_SUN;

const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
/// "As an additional cost to cast this spell, discard a card. Draw two cards."
const VOICE: &str = names::TORMENTING_VOICE;
/// "Target player discards two cards." It has cycling {2}.
const UNBURDEN: &str = names::UNBURDEN;
/// An instant with madness {1}{R}.
const REASON: &str = names::ABANDON_REASON;
/// A land that taps for {B} or {R}.
const BADLANDS: &str = names::BADLANDS;
const COUNTERSPELL: &str = names::COUNTERSPELL;
/// "Copy target instant or sorcery spell. You may choose new targets for the copy."
const COPIER: &str = names::REVERBERATE;
/// "When this creature enters, target instant or sorcery card in your graveyard gains flashback
/// until end of turn. The flashback cost is equal to its mana cost."
const SNAPCASTER: &str = names::SNAPCASTER_MAGE;

/// A card discarded for a cost, one cycled and those another player's spell took all count, and a
/// card put into the graveyard in any other way doesn't.
pub const DISCARDED: &[Scenario] = &[
    Scenario::new("Shadow of the Grave returns a cycled card and one discarded for a cost")
        .interaction(&[UNBURDEN, VOICE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHADOW, UNBURDEN, VOICE, BEARS])
        .graveyard(P0, &[props::VANILLA.card])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.activates(UNBURDEN, 1),
            Resolve,
            ME.casts(VOICE),
            ME.picks(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(SHADOW),
            Resolve,
            ME.has(Zone::Hand, UNBURDEN, 1),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            ME.has(Zone::Graveyard, VOICE, 1),
            ME.has(Zone::Graveyard, SHADOW, 1),
        ]),
    Scenario::new("Shadow of the Grave returns what an opponent's Unburden took, and only yours")
        .interaction(&[UNBURDEN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[SWAMP; 5])
        .hand(P0, &[SHADOW, BEARS, MOUNTAIN])
        .hand(P1, &[UNBURDEN, UNBURDEN])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            THEM.activates(UNBURDEN, 1),
            Resolve,
            THEM.casts(UNBURDEN),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(BEARS),
            ME.picks(MOUNTAIN),
            THEM.passes(),
            ME.casts(SHADOW),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
            THEM.has(Zone::Graveyard, UNBURDEN, 2),
        ]),
    Scenario::new("Shadow of the Grave leaves a card discarded on an earlier turn")
        .interaction(&[VOICE])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHADOW, VOICE, BEARS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(VOICE),
            ME.picks(BEARS),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.casts(SHADOW),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Shadow of the Grave returns a card whose madness was declined")
        .interaction(&[VOICE, REASON])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHADOW, VOICE, REASON])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(VOICE),
            ME.picks(REASON),
            Resolve,
            ME.no(),
            Resolve,
            ME.has(Zone::Graveyard, REASON, 1),
            ME.casts(SHADOW),
            Resolve,
            ME.has(Zone::Hand, REASON, 1),
        ]),
    Scenario::new("Shadow of the Grave leaves a card that was cast for its madness cost")
        .interaction(&[UNBURDEN, REASON, BADLANDS])
        .at(2, P1, TurnStep::PrecombatMain)
        // Each land pays for anything, so the oracles need not tap the same ones.
        .battlefield(P0, &[BADLANDS, BADLANDS, BADLANDS, BADLANDS, BEARS])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P0, &[SHADOW, REASON, MOUNTAIN])
        .hand(P1, &[UNBURDEN])
        .actions(&[
            THEM.casts(UNBURDEN),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(REASON),
            ME.picks(MOUNTAIN),
            Resolve,
            ME.yes(),
            ME.target_count(1),
            Resolve,
            ME.has(Zone::Graveyard, REASON, 1),
            THEM.passes(),
            ME.casts(SHADOW),
            ME.has(Zone::Graveyard, REASON, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
        ]),
];

/// The first spell counts once it is cast, whatever becomes of it. A copy counts neither as the
/// first nor as the second, an opponent's spell never does, and the second must be cast from a hand.
pub const NAMED: &[Scenario] = &[
    Scenario::new("The first Approach of the Second Sun goes seventh from the top")
        .battlefield(P0, &[PLAINS; 7])
        .hand(P0, &[APPROACH])
        .library(P0, &[ISLAND; 8])
        .actions(&[
            ME.casts(APPROACH),
            Resolve,
            ME.life(27),
            ME.has(Zone::Library, APPROACH, 1),
            ME.library_top(&[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, APPROACH]),
        ]),
    Scenario::new("The second Approach of the Second Sun wins though the first was countered")
        .battlefield(P0, &[PLAINS; 14])
        .hand(P0, &[APPROACH, APPROACH])
        .library(P0, &[ISLAND; 8])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(APPROACH),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, APPROACH, 1),
            ME.casts(APPROACH),
            Resolve,
            wins(ME),
        ]),
    Scenario::new(
        "A copy of Approach of the Second Sun counts neither as the first nor the second",
    )
    .interaction(&[COPIER])
    .battlefield(
        P0,
        &[
            PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN,
        ],
    )
    .hand(P0, &[APPROACH, COPIER])
    .library(P0, &[ISLAND; 8])
    .actions(&[
        ME.casts(APPROACH),
        ME.casts(COPIER),
        Resolve,
        Resolve,
        ME.life(27),
        ME.has(Zone::Library, APPROACH, 0),
        Resolve,
        ME.life(34),
        ME.has(Zone::Library, APPROACH, 1),
    ]),
    Scenario::new("An opponent's Approach of the Second Sun is not another that you cast")
        .battlefield(P0, &[PLAINS; 7])
        .battlefield(P1, &[PLAINS; 7])
        .hand(P0, &[APPROACH])
        .hand(P1, &[APPROACH])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .actions(&[
            ME.casts(APPROACH),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(APPROACH),
            Resolve,
            THEM.life(27),
        ]),
    Scenario::new("Approach of the Second Sun cast from a graveyard wins nothing")
        .interaction(&[SNAPCASTER])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[APPROACH, SNAPCASTER])
        .library(P0, &[ISLAND; 8])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(APPROACH),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.casts(SNAPCASTER),
            Resolve,
            Resolve,
            ME.casts(APPROACH),
            Resolve,
            ME.life(27),
            ME.has(Zone::Exile, APPROACH, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SHADOW, DISCARDED), (APPROACH, NAMED)];
