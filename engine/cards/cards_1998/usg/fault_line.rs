// Generated from the card store by `just card header`: notes go below the end marker.
//! Fault Line {X}{R}{R}
//! Instant
//!
//! Fault Line deals X damage to each creature without flying and each player.
// End of the generated card header.
// Provisional (unread f318026dd6e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaultLine
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
        ),
        amount: Amount::X,
    })])
    .card();
