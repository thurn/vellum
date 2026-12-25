// Generated from the card store by `just card header`: notes go below the end marker.
//! Apocalypse {2}{R}{R}{R}
//! Sorcery
//!
//! Exile all permanents. You discard your hand.
// End of the generated card header.
// Provisional (unread 426bff2ec4bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Apocalypse
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Any)),
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
    ]))])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop])])
    .card();
