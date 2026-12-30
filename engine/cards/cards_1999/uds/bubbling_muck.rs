// Generated from the card store by `just card header`: notes go below the end marker.
//! Bubbling Muck {B}
//! Sorcery
//!
//! Until end of turn, whenever a player taps a Swamp for mana, that player adds an additional {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXTRA_BLACK: ManaChange = ManaChange::Adds {
    tapped: Tapped::A(Filter::Subtype(Subtype::Swamp)),
    added: Added::Of(ManaSet::one(ManaColor::Black)),
    produced: None,
};

pub static CARD: CardDef = Printed::BubblingMuck
    .abilities(&[Ability::spell().effect(&change_mana(&EXTRA_BLACK, Duration::EndOfTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
