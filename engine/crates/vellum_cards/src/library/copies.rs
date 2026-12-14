//! Payments and copies made as a spell is cast: extort's drain as its controller casts a spell
//! ([CR 702.101a]) and squad's token copies for each time its cost was paid ([CR 702.157a]).
//!
//! [CR 702.101a]: https://yawgatog.com/resources/magic-rules/#R702101a
//! [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};

use vellum_scenario_types::{ME, Resolve, THEM};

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
