// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekmaw {4}{B}
//! Creature — Elemental, 3/2
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! When this creature enters, destroy target nonartifact, nonblack creature.
//! Evoke {1}{B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread ab13019199ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shriekmaw
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{B}"),
        parts: &[],
    }])
    .card();
