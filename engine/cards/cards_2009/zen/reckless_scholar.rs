// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Scholar {2}{U}
//! Creature — Human Wizard, 2/1
//!
//! {T}: Target player draws a card, then discards a card.
// End of the generated card header.
// Provisional (unread f7825006b5cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessScholar
    .abilities(&[Ability::activated(Cost::TAP)
        .joined(&[vellum_card::Join::Then])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 1),
            discard(target_player(), 1),
        ]))])
    .card();
