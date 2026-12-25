// Generated from the card store by `just card header`: notes go below the end marker.
//! An-Havva Inn {1}{G}{G}
//! Sorcery
//!
//! You gain X plus 1 life, where X is the number of green creatures on the battlefield.
// End of the generated card header.
// Provisional (unread 2489da358d17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnHavvaInn
    .abilities(&[Ability::spell().where_x().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Plus(
            1,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
                Filter::Colors(Colors::GREEN),
            ]))),
        ),
    })])
    .card();
