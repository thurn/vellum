// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead-Iron Sledge {1}
//! Artifact — Equipment
//!
//! Whenever equipped creature blocks or becomes blocked by a creature, destroy both creatures.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const BLOCK: Trigger = Trigger::of(
    TriggerEvent::BlocksOrBecomesBlocked {
        by: Some(&creature()),
    },
    Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::DeadIronSledge
    .abilities(&[
        Ability::triggered(&BLOCK).effect(&destroy(Objects::And(
            &Objects::Carried,
            &Objects::TriggeredOn,
        ))),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature that blocked and the equipped one that it blocked.
        Scenario::new("Dead-Iron Sledge destroys the equipped attacker and its blocker")
            .battlefield(
                P0,
                &[
                    Card::DeadIronSledge,
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.activates(Card::DeadIronSledge, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                ME.controls(Card::DeadIronSledge, 1),
            ]),
    ];
}
