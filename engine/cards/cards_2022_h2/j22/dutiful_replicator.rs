// Generated from the card store by `just card header`: notes go below the end marker.
//! Dutiful Replicator {3}
//! Artifact Creature — Assembly-Worker, 3/2
//!
//! When this creature enters, you may pay {1}. When you do, create a token that's a copy of target
//! token you control not named Dutiful Replicator.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutifulReplicator
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Token,
                    Filter::Not(&Filter::Named("Dutiful Replicator")),
                ]),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
