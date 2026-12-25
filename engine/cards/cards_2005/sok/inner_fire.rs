// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner Fire {3}{R}
//! Sorcery
//!
//! Add {R} for each card in your hand.
// End of the generated card header.
// Provisional (unread 70990046cbb1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnerFire
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
    ))])
    .card();
