// Generated from the card store by `just card header`: notes go below the end marker.
//! Armistice {2}{W}
//! Enchantment
//!
//! {3}{W}{W}: You draw a card and target opponent gains 3 life.
// End of the generated card header.
// Provisional (unread 2842bdd19c8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Armistice
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}{W}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(you(), 1), gain_life(target_player(), 3)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
