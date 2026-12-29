// Generated from the card store by `just card header`: notes go below the end marker.
//! Apex Devastator {8}{G}{G}
//! Creature — Chimera Hydra, 10/10
//!
//! Cascade, cascade, cascade, cascade (When you cast this spell, exile cards from the top of your
//! library until you exile a nonland card that costs less. You may cast it without paying its mana
//! cost. Put the exiled cards on the bottom in a random order. Multiple instances of cascade each
//! trigger separately.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApexDevastator
    .abilities(&[
        Ability::cascade(),
        Ability::cascade(),
        Ability::cascade(),
        Ability::cascade(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
