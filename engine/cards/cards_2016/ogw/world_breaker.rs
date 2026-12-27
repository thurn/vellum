// Generated from the card store by `just card header`: notes go below the end marker.
//! World Breaker {6}{G}
//! Creature — Eldrazi, 5/7
//!
//! Devoid (This card has no color.)
//! When you cast this spell, exile target artifact, enchantment, or land.
//! Reach
//! {2}{C}, Sacrifice a land: Return this card from your graveyard to your hand. ({C} represents
//! colorless mana.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldBreaker
    .keywords(Keywords::DEVOID.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&exile(target())),
        Ability::activated(Cost::of(
            mana("{2}{C}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
