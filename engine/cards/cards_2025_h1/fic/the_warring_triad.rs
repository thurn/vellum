// Generated from the card store by `just card header`: notes go below the end marker.
//! The Warring Triad {3}
//! Legendary Artifact Creature — God, 5/5
//!
//! Flying, trample, haste
//! As long as there are fewer than eight cards in your graveyard, The Warring Triad isn't a
//! creature.
//! {T}, Mill a card: Target player adds one mana of any color. (Activate only as an instant.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWarringTriad
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::LessThan,
                Amount::Fixed(8),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Mill(1)]))
            .target(&TargetSpec::player())
            .effect(&add_mana_of_one_color(target_player(), Amount::Fixed(1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
