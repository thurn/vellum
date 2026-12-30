// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Mirror {2}
//! Artifact
//!
//! Whenever a player casts a spell, if no colored mana was spent to cast it, counter that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidMirror
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ColorsSpentOf(Objects::TriggeredOn)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&counter(Objects::TriggeredOn)),
    ])
    .card();
