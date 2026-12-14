// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastly Discovery {2}{U}
//! Sorcery
//!
//! Draw two cards, then discard a card.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlyDiscovery
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))])
    .casting(&[CastingOption::Conspire])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
