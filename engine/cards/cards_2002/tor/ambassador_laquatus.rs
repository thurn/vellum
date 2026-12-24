// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambassador Laquatus {1}{U}{U}
//! Legendary Creature — Merfolk Wizard, 1/3
//!
//! {3}: Target player mills three cards.
// End of the generated card header.
// Provisional (unread 30b8946ee393, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbassadorLaquatus
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3))])
    .card();
