// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Mind {3}{B}
//! Sorcery
//!
//! Each other player discards a card. You draw a card for each card discarded this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyphonMind
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard(Players::EachOther(&Players::You), 1),
        Effect::Draw {
            player: you(),
            count: Amount::DiscardedThisWayBy(Players::EachOther(&Players::You)),
        },
    ]))])
    .card();
