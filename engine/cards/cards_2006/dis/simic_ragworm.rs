// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Ragworm {3}{G}
//! Creature — Worm, 3/3
//!
//! {U}: Untap this creature.
// End of the generated card header.
// Provisional (unread 672c11171af9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicRagworm
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this()))])
    .card();
