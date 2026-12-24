// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Ghoul {2}{B}
//! Creature — Zombie, 2/1
//!
//! Pay 2 life: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 7b406186d1f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodGhoul
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&regenerate(this()))
    ])
    .card();
