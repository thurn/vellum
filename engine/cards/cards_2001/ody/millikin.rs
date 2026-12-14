// Generated from the card store by `just card header`: notes go below the end marker.
//! Millikin {2}
//! Artifact Creature — Construct, 0/1
//!
//! {T}, Mill a card: Add {C}. (Activate only as an instant. To mill a card, put the top card of
//! your library into your graveyard.)
// End of the generated card header.

use crate::prelude::*;

// Not a mana ability: its cost moves a card from the library (see CR 605.1a), so it uses the
// stack.
pub static CARD: CardDef = Printed::Millikin
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::TAP, CostPart::Mill(1)],
    ))
    .effect(&add_mana_of_kind(
        you(),
        ManaColor::Colorless,
        Amount::Fixed(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
