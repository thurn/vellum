// Generated from the card store by `just card header`: notes go below the end marker.
//! Smallpox {B}{B}
//! Sorcery
//!
//! Each player loses 1 life, discards a card, sacrifices a creature of their choice, then
//! sacrifices a land of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smallpox
    .abilities(&[Ability::spell().effect(&sequence(&[
        lose_life(each_player(), 1),
        discard(each_player(), 1),
        sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 1),
        sacrifice_chosen(each_player(), Filter::Types(Types::LAND), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
