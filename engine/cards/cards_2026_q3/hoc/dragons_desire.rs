// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Desire {2}{R}{R}
//! Sorcery
//!
//! Add {R} for each artifact your opponents control.
// End of the generated card header.
// Provisional (unread ed2582c67e9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsDesire
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ))])
    .card();
