// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Lawbringer {1}{W}{B}
//! Creature — Vampire Assassin, 3/2
//!
//! When this creature enters, you may sacrifice another creature. When you do, destroy target
//! nonland permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessLawbringer
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .card();
