// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Drop {9}{B}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Target player sacrifices two creatures of their choice.
// End of the generated card header.
// Provisional (unread c13664468492, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadDrop
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::Types(Types::CREATURE),
            2,
        ))])
    .card();
