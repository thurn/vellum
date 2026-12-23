// Generated from the card store by `just card header`: notes go below the end marker.
//! Louisoix's Sacrifice {U}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a legendary creature or pay {2}.
//! Counter target activated ability, triggered ability, or noncreature spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LouisoixsSacrifice
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]))]),
        Cost::mana(mana("{2}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
