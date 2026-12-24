// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich's Caress {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. You gain 3 life.
// End of the generated card header.
// Provisional (unread 40433f71d83d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LichsCaress
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
