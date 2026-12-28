//! Blight as an additional cost ([CR 701.68a](https://yawgatog.com/resources/magic-rules/#R70168a)):
//! "To “blight N” means to put N -1/-1 counters on a creature you control." Bogslither's
//! Embrace's "blight 1 or pay {3}" blights where its caster controls a creature and has no
//! {3} to spare, and pays the {3} where they control none (CR 701.68b). A creature
//! sacrificed to Phyrexian Altar for the mana can't then be blighted (CR 601.2g: "Mana
//! abilities must be activated before costs are paid").
//!
//! Pyrrhic Strike's "you may blight 2" is an optional cost that is chosen with the cast, and a
//! spell that pays it chooses both of its modes.

use vellum_card::{Castings, DecisionKind, FaceIx};
use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const EMBRACE: &str = names::BOGSLITHERS_EMBRACE;

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Bogslither's Embrace blights a 2/2, which survives as a 1/1")
        .battlefield(
            P0,
            &[props::GREEN_CREATURE.card, names::SWAMP, names::SWAMP],
        )
        .hand(P0, &[EMBRACE])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(EMBRACE),
            ME.targets(props::FLIER.card),
            ME.counters(props::GREEN_CREATURE.card, CounterKind::MinusOne, 1),
            ME.pt(props::GREEN_CREATURE.card, 1, 1),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
            ME.has(Zone::Battlefield, props::GREEN_CREATURE.card, 1),
        ]),
    Scenario::new("Bogslither's Embrace costs {3} more without a creature to blight")
        .battlefield(P0, &[names::SWAMP; 5])
        .hand(P0, &[EMBRACE])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(EMBRACE),
            ME.tapped(names::SWAMP, 5),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
        ]),
    Scenario::new("Bogslither's Embrace may blight a creature the counter kills")
        .battlefield(P0, &[props::VANILLA.card, names::SWAMP, names::SWAMP])
        .hand(P0, &[EMBRACE])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(EMBRACE),
            ME.targets(props::FLIER.card),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
        ]),
    Scenario::new("Bogslither's Embrace's -1/-1 counter cancels a +1/+1 counter")
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .permanents(
            P0,
            &[Permanent::new(props::VANILLA.card).counters(CounterKind::PlusOne, 1)],
        )
        .hand(P0, &[EMBRACE])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(EMBRACE),
            ME.targets(props::FLIER.card),
            ME.counters(props::VANILLA.card, CounterKind::PlusOne, 0),
            ME.counters(props::VANILLA.card, CounterKind::MinusOne, 0),
            ME.pt(props::VANILLA.card, 2, 1),
        ]),
    Scenario::new("Bogslither's Embrace can't sacrifice the creature it would blight for mana")
        .interaction(&[names::PHYREXIAN_ALTAR])
        .battlefield(
            P0,
            &[
                names::PHYREXIAN_ALTAR,
                props::GREEN_CREATURE.card,
                names::SWAMP,
            ],
        )
        .hand(P0, &[EMBRACE])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: EMBRACE,
            available: false,
        })]),
    Scenario::new("Bogslither's Embrace beside Phyrexian Altar blights without sacrificing")
        .interaction(&[names::PHYREXIAN_ALTAR])
        .battlefield(
            P0,
            &[
                names::PHYREXIAN_ALTAR,
                props::GREEN_CREATURE.card,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[EMBRACE])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(EMBRACE),
            ME.targets(props::FLIER.card),
            ME.tapped(names::SWAMP, 2),
            ME.counters(props::GREEN_CREATURE.card, CounterKind::MinusOne, 1),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
            ME.has(Zone::Battlefield, props::GREEN_CREATURE.card, 1),
        ]),
];

const STRIKE: &str = names::PYRRHIC_STRIKE;

/// Player 0 casts Pyrrhic Strike and blights 2 for it.
const BLIGHTING: Action = Action::Cast {
    player: P0,
    card: STRIKE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

const fn mode(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// Player 0 has a 2/1 and a 2/2, and player 1 has an artifact and a creature with mana value 3.
const fn strike(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(
            P0,
            &[
                props::VANILLA.card,
                props::GREEN_CREATURE.card,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[STRIKE])
        .battlefield(P1, &[props::ARTIFACT.card, props::FLIER.card])
}

/// One mode, or both for one creature's two -1/-1 counters.
pub const STRIKES: &[Scenario] = &[
    strike("Pyrrhic Strike blights a creature with toughness 1 and carries out both modes")
        .actions(&[
            BLIGHTING,
            mode(0),
            ME.picks(props::VANILLA.card),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            ME.pt(props::GREEN_CREATURE.card, 2, 2),
            Resolve,
            THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
        ]),
    strike("Pyrrhic Strike without a blight destroys only an artifact").actions(&[
        ME.casts(STRIKE),
        mode(0),
        ME.controls(props::VANILLA.card, 1),
        Resolve,
        THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
        THEM.controls(props::FLIER.card, 1),
        ME.controls(props::VANILLA.card, 1),
        ME.pt(props::GREEN_CREATURE.card, 2, 2),
    ]),
    strike("Pyrrhic Strike without a blight destroys only a creature").actions(&[
        ME.casts(STRIKE),
        mode(1),
        Resolve,
        THEM.has(Zone::Graveyard, props::FLIER.card, 1),
        THEM.controls(props::ARTIFACT.card, 1),
        ME.controls(props::VANILLA.card, 1),
        ME.pt(props::GREEN_CREATURE.card, 2, 2),
    ]),
    Scenario::new("Pyrrhic Strike destroys the artifact after its creature is returned to hand")
        .interaction(&[names::UNSUMMON])
        .battlefield(
            P0,
            &[
                props::GREEN_CREATURE.card,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[STRIKE])
        .battlefield(
            P1,
            &[props::ARTIFACT.card, props::FLIER.card, names::ISLAND],
        )
        .hand(P1, &[names::UNSUMMON])
        .actions(&[
            BLIGHTING,
            mode(0),
            ME.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
            THEM.casts(names::UNSUMMON),
            // Nobody can respond again, so the spell below it resolves too.
            Resolve,
            THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            THEM.has(Zone::Hand, props::FLIER.card, 1),
        ]),
    Scenario::new("Both modes of Pyrrhic Strike may target one artifact creature")
        .interaction(&[names::JUGGERNAUT])
        .battlefield(
            P0,
            &[
                props::GREEN_CREATURE.card,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[STRIKE])
        .battlefield(P1, &[names::JUGGERNAUT])
        .actions(&[
            BLIGHTING,
            mode(0),
            ME.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
            Resolve,
            THEM.has(Zone::Graveyard, names::JUGGERNAUT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(names::BOGSLITHERS_EMBRACE, SCENARIOS), (STRIKE, STRIKES)];
