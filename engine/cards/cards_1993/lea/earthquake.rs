// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthquake {X}{R}
//! Sorcery
//!
//! Earthquake deals X damage to each creature without flying and each player.
// End of the generated card header.
// Provisional (unread ad32231f8cf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Earthquake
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
