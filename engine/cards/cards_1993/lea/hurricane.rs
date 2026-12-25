// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurricane {X}{G}
//! Sorcery
//!
//! Hurricane deals X damage to each creature with flying and each player.
// End of the generated card header.
// Provisional (unread 80be4a6de930, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hurricane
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
