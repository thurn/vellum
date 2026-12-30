// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Resurgence {2}{G}{G}
//! Sorcery
//!
//! Each player draws a card for each creature card in their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesResurgence
    .abilities(&[Ability::spell().effect(&for_each_player(
        Players::EachPlayer,
        &Effect::Draw {
            player: that_player(),
            count: Amount::Count(&cards_in(Zone::Graveyard, &Players::ThatPlayer, creature())),
        },
    ))])
    .card();
