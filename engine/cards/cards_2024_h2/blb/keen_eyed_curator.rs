// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen-Eyed Curator {G}{G}
//! Creature — Raccoon Scout, 3/3
//!
//! As long as there are four or more card types among cards exiled with this creature, it gets
//! +4/+4 and has trample.
//! {1}: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeenEyedCurator
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::CardTypesAmong(&Objects::ExiledWithThis),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&exile_linked(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
