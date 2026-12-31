// Generated from the card store by `just card header`: notes go below the end marker.
//! Erosion {U}{U}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! At the beginning of the upkeep of enchanted land's controller, destroy that land unless that
//! player pays {1} or 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_MANA_OR_LIFE: &[Cost] = &[
    Cost::mana(mana("{1}")),
    Cost::of_parts(&[CostPart::Life(1)]),
];

pub static CARD: CardDef = Printed::Erosion
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&unless(
            &destroy(Objects::AttachedTo),
            that_player(),
            Cost::of_parts(&[CostPart::OneOf(ONE_MANA_OR_LIFE)]),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
