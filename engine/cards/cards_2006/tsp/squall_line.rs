// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall Line {X}{G}{G}
//! Instant
//!
//! Squall Line deals X damage to each creature with flying and each player.
// End of the generated card header.
// Provisional (unread 2ea7f7ac6ca3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquallLine
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])),
        ),
        amount: Amount::X,
    })])
    .card();
