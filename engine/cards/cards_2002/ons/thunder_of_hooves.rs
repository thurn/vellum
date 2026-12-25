// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder of Hooves {3}{R}
//! Sorcery
//!
//! Thunder of Hooves deals X damage to each creature without flying and each player, where X is the
//! number of Beasts on the battlefield.
// End of the generated card header.
// Provisional (unread 31e8b458b5e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderOfHooves
    .abilities(&[Ability::spell().where_x().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
        ),
        amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Beast))),
    })])
    .card();
