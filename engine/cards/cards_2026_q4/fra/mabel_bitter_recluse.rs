// Generated from the card store by `just card header`: notes go below the end marker.
//! Mabel, Bitter Recluse {B}
//! Legendary Creature — Mouse Warlock, 1/1
//!
//! Deathtouch
//! When Mabel enters, remove up to three counters from another target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 0efc063f71aa, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MabelBitterRecluse
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )
            .other(),
        )
        .effect(&remove_up_to_counters(target(), None, 3))])
    .card();
