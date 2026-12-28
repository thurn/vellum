// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimebound Dead {B}
//! Snow Creature — Skeleton, 1/1
//!
//! {S}: Regenerate this creature. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimeboundDead
    .abilities(&[Ability::activated(Cost::mana(mana("{S}"))).effect(&regenerate(this()))])
    .card();
