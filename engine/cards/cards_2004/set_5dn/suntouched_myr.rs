// Generated from the card store by `just card header`: notes go below the end marker.
//! Suntouched Myr {3}
//! Artifact Creature — Myr, 0/0
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
// End of the generated card header.
// Provisional (unread ec957a1da233, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuntouchedMyr
    .abilities(&[Ability::sunburst()])
    .card();
