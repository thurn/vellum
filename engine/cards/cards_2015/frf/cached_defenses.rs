// Generated from the card store by `just card header`: notes go below the end marker.
//! Cached Defenses {2}{G}
//! Sorcery
//!
//! Bolster 3. (Choose a creature with the least toughness among creatures you control and put three
//! +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread 06e500ddb44b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CachedDefenses
    .abilities(&[Ability::spell().effect(&bolster(3))])
    .card();
