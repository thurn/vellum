// Generated from the card store by `just card header`: notes go below the end marker.
//! Numai Outcast {3}{B}
//! Creature — Human Samurai, 1/1
//!
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! {B}, Pay 5 life: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 51a7783a5866, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NumaiOutcast
    .abilities(&[
        Ability::bushido(2),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(5)])).effect(&regenerate(this())),
    ])
    .card();
