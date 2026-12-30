// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Witch {2}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {B}, {T}, Discard a card: Add {B}{B}{B}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogWitch
    .abilities(&[Ability::mana(
        Cost::of(
            mana("{B}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ),
        ManaSet::of(ManaColor::Black, 3),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
