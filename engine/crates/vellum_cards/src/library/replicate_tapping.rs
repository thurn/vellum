//! Rules-library scenarios for a replicate cost paid by tapping permanents, "Replicate—Tap an
//! untapped Dalek you control" ([CR 702.56a]): "you may pay [cost] any number of times". "A player
//! can't pay a cost without having the necessary resources to pay it fully" ([CR 118.3]), so each
//! payment taps another one. A creature with changeling is a Dalek (see CR 702.73a). Also one of a replicate cost
//! that a rule makes equal to a Saga's mana cost.
//!
//! [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const EXTERMINATE: &str = names::EXTERMINATE;
const DALEK: &str = names::UNIVERSAL_AUTOMATON;

const fn start(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[DALEK])
        .hand(P0, &[EXTERMINATE])
        .battlefield(P0, &[names::SWAMP; 3])
}

pub const REPLICATE_TAPPING: &[Scenario] = &[
    // One of the three Daleks is tapped already, so the cost can be paid twice. The original
    // destroys the last creature, and each of the three makes its controller lose 3 life.
    start("Tapping two Daleks for Exterminate!'s replicate makes two copies")
        .permanents(
            P0,
            &[
                Permanent::new(DALEK),
                Permanent::new(DALEK),
                Permanent::new(DALEK).tapped(),
            ],
        )
        .battlefield(
            P1,
            &[
                props::GREEN_CREATURE.card,
                props::GREEN_WHITE_CREATURE.card,
                props::FLIER.card,
            ],
        )
        .actions(&[
            ME.casts(EXTERMINATE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.targets(props::GREEN_CREATURE.card),
            ME.tapped(DALEK, 3),
            Resolve,
            ME.targets(props::GREEN_WHITE_CREATURE.card),
            ME.targets(props::FLIER.card),
            Resolve,
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
            THEM.has(Zone::Graveyard, props::GREEN_WHITE_CREATURE.card, 1),
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            THEM.life(11),
        ]),
    start("Paying Exterminate!'s replicate cost once taps one of two Daleks")
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::SWAMP, DALEK, DALEK],
        )
        .battlefield(
            P1,
            &[props::GREEN_CREATURE.card, props::GREEN_WHITE_CREATURE.card],
        )
        .actions(&[
            ME.casts(EXTERMINATE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.targets(props::GREEN_CREATURE.card),
            ME.tapped(DALEK, 1),
            Resolve,
            ME.targets(props::GREEN_WHITE_CREATURE.card),
            Resolve,
            THEM.life(17),
            Resolve,
            THEM.life(14),
            THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
            THEM.has(Zone::Graveyard, props::GREEN_WHITE_CREATURE.card, 1),
            ME.tapped(DALEK, 1),
        ]),
    start("A player whose only Dalek is tapped is not asked to replicate")
        .permanents(P0, &[Permanent::new(DALEK).tapped()])
        .battlefield(P1, &[props::GREEN_CREATURE.card])
        .actions(&[
            ME.casts(EXTERMINATE),
            ME.targets(props::GREEN_CREATURE.card),
            Resolve,
            THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
            THEM.life(17),
        ]),
];

const SAGA: &str = names::HISTORY_OF_BENALIA;

pub const SAGA_REPLICATE: &[Scenario] = &[
    // {1}{W}{W} for the Saga and as much for the one copy, which resolves first and becomes a
    // token (CR 707.10f). Each of the two makes a Knight on its first chapter.
    Scenario::new("A Saga replicated for its mana cost has a token copy")
        .interaction(&[SAGA])
        .battlefield(P0, &[names::IAN_CHESTERTON])
        .permanents(P0, &[Permanent::new(names::PLAINS); 6])
        .hand(P0, &[SAGA])
        .actions(&[
            ME.casts(SAGA),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.tapped(names::PLAINS, 6),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(SAGA, 1),
            Resolve,
            Resolve,
            ME.controls(SAGA, 2),
            Resolve,
            stack(0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EXTERMINATE, REPLICATE_TAPPING),
    (names::IAN_CHESTERTON, SAGA_REPLICATE),
];
