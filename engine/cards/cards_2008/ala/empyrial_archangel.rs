// Generated from the card store by `just card header`: notes go below the end marker.
//! Empyrial Archangel {4}{G}{W}{W}{U}
//! Creature — Angel, 5/8
//!
//! Flying
//! Shroud (This creature can't be the target of spells or abilities.)
//! All damage that would be dealt to you is dealt to this creature instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmpyrialArchangel
    .keywords(Keywords::FLYING.union(Keywords::SHROUD))
    .abilities(&[Ability::replacing(&Replacement::redirects_damage(
        Players::You,
        Objects::This,
    ))])
    .card();
