// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Flowering {5}{G}
//! Sorcery
//!
//! Draw a card for each creature card in your graveyard.
// End of the generated card header.
// Provisional (unread 14263eda41a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimFlowering
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )),
    })])
    .card();
