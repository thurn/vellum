// Generated from the card store by `just card header`: notes go below the end marker.
//! Delete {X}{R}{R}
//! Sorcery
//!
//! Delete deals X damage to each nonartifact creature and each player.
// End of the generated card header.
// Provisional (unread 7f2b93484da8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Delete
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ])),
        ),
        amount: Amount::X,
    })])
    .card();
