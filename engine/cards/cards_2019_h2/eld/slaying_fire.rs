// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaying Fire {2}{R}
//! Instant
//!
//! Slaying Fire deals 3 damage to any target.
//! Adamant — If at least three red mana was spent to cast this spell, it deals 4 damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlayingFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::SpentMana(mana("{R}{R}{R}")),
            &deal_damage_to_any_target(4),
            &deal_damage_to_any_target(3),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
