// Generated from the card store by `just card header`: notes go below the end marker.
//! Presence of the Wise {2}{W}{W}
//! Sorcery
//!
//! You gain 2 life for each card in your hand.
// End of the generated card header.
// Provisional (unread 3adce5900e87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PresenceOfTheWise
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        ),
    })])
    .card();
