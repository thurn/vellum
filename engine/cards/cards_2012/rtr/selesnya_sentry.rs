// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Sentry {2}{W}
//! Creature — Elephant Soldier, 3/2
//!
//! {5}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 721dca829a2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaSentry
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&regenerate(this()))])
    .card();
