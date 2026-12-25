// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Earthquake {X}{R}
//! Sorcery
//!
//! Rolling Earthquake deals X damage to each creature without horsemanship and each player.
// End of the generated card header.
// Provisional (unread dcaa6129a6ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollingEarthquake
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::HORSEMANSHIP)),
            ])),
        ),
        amount: Amount::X,
    })])
    .card();
