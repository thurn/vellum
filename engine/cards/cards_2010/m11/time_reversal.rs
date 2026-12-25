// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Reversal {3}{U}{U}
//! Sorcery
//!
//! Each player shuffles their hand and graveyard into their library, then draws seven cards. Exile
//! Time Reversal.
// End of the generated card header.
// Provisional (unread bd36653712b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeReversal
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle_into(
            each_player(),
            Objects::CardsIn {
                players: &each_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        draw(each_player(), 7),
        exile(this()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();
