// Generated from the card store by `just card header`: notes go below the end marker.
//! Nutrient Block {1}
//! Artifact — Food
//!
//! Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NutrientBlock
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
