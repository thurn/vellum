// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Peel {B}
//! Sorcery
//!
//! Buyback {2}{B}{B} (You may pay an additional {2}{B}{B} as you cast this spell. If you do, put
//! this card into your hand as it resolves.)
//! Target player discards a card.
// End of the generated card header.
// Phase draft 0b0093399cfd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindPeel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .casting(&[CastingOption::Buyback(mana("{2}{B}{B}"))])
    .card();
