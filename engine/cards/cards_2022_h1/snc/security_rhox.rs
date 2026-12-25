// Generated from the card store by `just card header`: notes go below the end marker.
//! Security Rhox {2}{R}{G}
//! Creature — Rhino Warrior, 5/4
//!
//! You may pay {R}{G} rather than pay this spell's mana cost. Spend only mana produced by Treasures
//! to cast it this way.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecurityRhox
    .casting(&[CastingOption::AlternativeFrom {
        cost: mana("{R}{G}"),
        from: Subtype::Treasure,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
