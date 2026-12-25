// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa's Secret {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards. You mill two cards.
// End of the generated card header.
// Provisional (unread 39db5a5bc019, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshasasSecret
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[discard(target_player(), 2), mill(you(), 2)]))])
    .wordings(&[Wording::of(0).says_you()])
    .card();
