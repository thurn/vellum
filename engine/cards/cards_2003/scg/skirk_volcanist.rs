// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Volcanist {3}{R}
//! Creature — Goblin, 3/1
//!
//! Morph—Sacrifice two Mountains. (You may cast this card face down as a 2/2 creature for {3}. Turn
//! it face up any time for its morph cost.)
//! When this creature is turned face up, it deals 3 damage divided as you choose among one, two, or
//! three target creatures.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirkVolcanist
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature().range(1, 3))
        .effect(&deal_divided(3))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::of_parts(&[
        CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
