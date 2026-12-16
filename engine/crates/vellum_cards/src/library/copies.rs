//! Payments and copies made as a spell is cast: extort's drain as its controller casts a spell
//! ([CR 702.101a]), squad's token copies for each time its cost was paid ([CR 702.157a]),
//! conspire's copy for tapping two creatures that share a color with the spell
//! ([CR 702.78a]), and demonstrate's copies for its controller and a chosen opponent
//! ([CR 702.144a]).
//!
//! [CR 702.101a]: https://yawgatog.com/resources/magic-rules/#R702101a
//! [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
//! [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
//! [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Pick, Scenario};

use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

/// Syndic of Tithes's extort, paid with the Plains as Lightning Bolt is cast: the trigger
/// resolves first, then the Bolt.
pub const EXTORT: &[Scenario] =
    &[
        Scenario::new("Extort drains the opponent as its controller casts Lightning Bolt")
            .interaction(&[names::LIGHTNING_BOLT])
            .battlefield(
                P0,
                &[names::SYNDIC_OF_TITHES, names::MOUNTAIN, names::PLAINS],
            )
            .hand(P0, &[names::LIGHTNING_BOLT])
            .actions(&[
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                THEM.life(19),
                ME.life(21),
                Resolve,
                THEM.life(16),
            ]),
    ];

/// Powder Ganger cast with its squad cost paid twice: the Ganger and its two token copies
/// enter, and the Ganger's own trigger destroys the artifact.
pub const SQUAD: &[Scenario] =
    &[
        Scenario::new("Squad paid twice makes two token copies of the creature")
            .battlefield(P0, &[names::MOUNTAIN; 7])
            .battlefield(P1, &[props::ARTIFACT.card])
            .hand(P0, &[names::POWDER_GANGER])
            .actions(&[
                ME.casts(names::POWDER_GANGER),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.tapped(names::MOUNTAIN, 7),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, names::POWDER_GANGER),
                ME.target_count(1),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.controls(names::POWDER_GANGER, 3),
                THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            ]),
    ];

/// Ghastly Discovery cast with conspire, tapping the two blue Sambars.
const CONSPIRED: Action = Action::Cast {
    player: P0,
    card: names::GHASTLY_DISCOVERY,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Ghastly Discovery conspired: the copy draws two and discards one, then the spell does the
/// same, so P0 draws four cards and discards two.
pub const CONSPIRE: &[Scenario] =
    &[
        Scenario::new("Ghastly Discovery conspired draws four cards and discards two")
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    props::VANILLA.card,
                    props::VANILLA.card,
                ],
            )
            .hand(P0, &[names::GHASTLY_DISCOVERY])
            .library(
                P0,
                &[names::PLAINS, names::SWAMP, names::FOREST, names::MOUNTAIN],
            )
            .actions(&[
                CONSPIRED,
                ME.tapped(props::VANILLA.card, 2),
                stack(2),
                Resolve,
                stack(2),
                Resolve,
                ME.picks(names::PLAINS),
                Resolve,
                ME.picks(names::SWAMP),
                ME.has(Zone::Graveyard, names::PLAINS, 1),
                ME.has(Zone::Graveyard, names::SWAMP, 1),
                ME.has(Zone::Hand, names::FOREST, 1),
                ME.has(Zone::Hand, names::MOUNTAIN, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];

/// Excavation Technique demonstrated against three nonland permanents: each of the two copies
/// and the spell destroys one, and each permanent's controller creates two Treasures.
pub const DEMONSTRATE: &[Scenario] =
    &[
        Scenario::new("Excavation Technique demonstrated destroys three permanents")
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    props::VANILLA.card,
                ],
            )
            .battlefield(P1, &[props::FLIER.card, props::GREEN_CREATURE.card])
            .hand(P0, &[names::EXCAVATION_TECHNIQUE])
            .actions(&[
                ME.casts(names::EXCAVATION_TECHNIQUE),
                ME.targets(props::FLIER.card),
                Resolve,
                ME.yes(),
                ME.targets(props::GREEN_CREATURE.card),
                THEM.targets(props::VANILLA.card),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(props::VANILLA.card, 0),
                THEM.controls(props::FLIER.card, 0),
                THEM.controls(props::GREEN_CREATURE.card, 0),
                ME.controls(crate::tokens::TREASURE_TOKEN, 2),
                THEM.controls(crate::tokens::TREASURE_TOKEN, 4),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SYNDIC_OF_TITHES, EXTORT),
    (names::POWDER_GANGER, SQUAD),
    (names::GHASTLY_DISCOVERY, CONSPIRE),
    (names::EXCAVATION_TECHNIQUE, DEMONSTRATE),
];
