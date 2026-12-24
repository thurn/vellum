// Generated from the card store by `just card header`: notes go below the end marker.
//! Playful Shove {1}{R}
//! Sorcery
//!
//! Playful Shove deals 1 damage to any target.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 09a78d76c5e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlayfulShove
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(1), draw(you(), 1)]))])
    .card();
