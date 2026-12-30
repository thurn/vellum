//! "If it wasn't cast", asked of a creature that entered: what nobody cast, whoever controls it now.
//! A spell that a player took from its caster was cast, though not by its controller.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const PRESTON: &str = names::PRESTON_THE_VANISHER;
const AUGMENTER: &str = names::RAPID_AUGMENTER;
const INVERT: &str = names::INVERT_POLARITY;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;

/// A seed whose first coin flip is won, so that Invert Polarity takes the spell.
const WON_SEED: u64 = 0;

/// The opponent casts Grizzly Bears, and P0 takes the spell with Invert Polarity.
const TAKEN: Scenario = Scenario::new("a creature spell taken from its caster")
    .interaction(&[INVERT])
    .seed(WON_SEED)
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P0, &[INVERT])
    .battlefield(P1, &[names::FOREST, names::FOREST])
    .hand(P1, &[BEARS]);

const COPIED: &[Scenario] = &[
    TAKEN
        .titled("Preston doesn't trigger on a creature whose spell another player cast")
        .battlefield(
            P0,
            &[PRESTON, names::ISLAND, names::ISLAND, names::MOUNTAIN],
        )
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(INVERT),
            ME.controls(BEARS, 1),
            stack(0),
        ]),
    // The creature that returns is a new object that nobody cast
    // ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)).
    Scenario::new("Preston copies a creature that was exiled and returned")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[PRESTON, BEARS, names::PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .actions(&[
            ME.casts(CLOUDSHIFT),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(BEARS, 2),
            ME.token_pt(BEARS, 0, 1),
            stack(0),
        ]),
    // The condition is checked again as the ability resolves, and how the creature entered
    // has not changed, so its last known values are copied
    // ([CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)).
    Scenario::new("Preston copies a returned creature that died in response")
        .interaction(&[CLOUDSHIFT, BOLT])
        .battlefield(P0, &[PRESTON, BEARS, names::PLAINS, names::MOUNTAIN])
        .hand(P0, &[CLOUDSHIFT, BOLT])
        .actions(&[
            ME.casts(CLOUDSHIFT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.token_pt(BEARS, 0, 1),
        ]),
];

const GREW: &[Scenario] = &[TAKEN
    .titled("Rapid Augmenter doesn't grow for a creature whose spell another player cast")
    .battlefield(
        P0,
        &[AUGMENTER, names::ISLAND, names::ISLAND, names::MOUNTAIN],
    )
    .actions(&[
        THEM.casts(BEARS),
        ME.casts(INVERT),
        ME.controls(BEARS, 1),
        ME.pt(AUGMENTER, 1, 3),
        stack(0),
    ])];

/// This module's scenarios by the card that asks, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(PRESTON, COPIED), (AUGMENTER, GREW)];
