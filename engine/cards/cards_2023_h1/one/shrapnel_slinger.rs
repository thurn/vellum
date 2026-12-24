// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrapnel Slinger {1}{R}
//! Artifact Creature — Phyrexian Beast, 2/2
//!
//! When this creature enters, you may sacrifice a creature. When you do, destroy target artifact an
//! opponent controls.
// End of the generated card header.
// Provisional (unread fe67b490ec92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrapnelSlinger
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
