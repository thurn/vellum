// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Crawler {1}{R}
//! Creature — Salamander, 1/2
//!
//! {R}: This creature gets +1/+0 until end of turn. Activate only if this creature is blocked.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderCrawler
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .only_if(&Condition::Is(Objects::This, Filter::Blocked))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
