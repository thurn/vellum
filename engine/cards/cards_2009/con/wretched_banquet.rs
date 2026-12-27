// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Banquet {B}
//! Sorcery
//!
//! Destroy target creature if it has the least power or is tied for least power among creatures on
//! the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedBanquet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Least(Stat::Power, &permanents(creature())),
            ),
            &destroy(target()),
        ))])
    .card();
