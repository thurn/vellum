// Generated from the card store by `just card header`: notes go below the end marker.
//! Peach Garden Oath {W}
//! Sorcery
//!
//! You gain 2 life for each creature you control.
// End of the generated card header.
// Provisional (unread d1a34edd6d22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeachGardenOath
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ),
    })])
    .card();
