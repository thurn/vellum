// Generated from the card store by `just card header`: notes go below the end marker.
//! Horrifying Revelation {B}
//! Sorcery
//!
//! Target player discards a card, then mills a card.
// End of the generated card header.
// Provisional (unread a251230e5198, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorrifyingRevelation
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 1),
            mill(target_player(), 1),
        ]))])
    .card();
