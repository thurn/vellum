// Generated from the card store by `just card header`: notes go below the end marker.
//! Óin the Brave {1}{R}
//! Legendary Creature — Dwarf Warrior, 1/3
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! As long as you have an enduring story, Óin gets +1/+0 and has haste.
//! {1}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OinTheBrave
    .keywords(Keywords::STORIED)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Holds(
                you(),
                vellum_card::PlayerDesignation::EnduringStory,
            )),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
