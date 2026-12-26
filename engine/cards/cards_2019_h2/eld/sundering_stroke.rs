// Generated from the card store by `just card header`: notes go below the end marker.
//! Sundering Stroke {6}{R}
//! Sorcery
//!
//! Sundering Stroke deals 7 damage divided as you choose among one, two, or three targets. If at
//! least seven red mana was spent to cast this spell, instead Sundering Stroke deals 7 damage to
//! each of those permanents and/or players.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderingStroke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&if_else(
            Condition::SpentMana(mana("{R}{R}{R}{R}{R}{R}{R}")),
            &deal_damage_to_any_target(7),
            &deal_divided(7),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
