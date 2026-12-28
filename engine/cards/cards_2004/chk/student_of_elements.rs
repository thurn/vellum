// Generated from the card store by `just card header`: notes go below the end marker.
//! Student of Elements {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! When this creature has flying, flip it.
//!
//! Tobita, Master of Winds
//! Legendary Creature — Human Wizard, 3/3
//!
//! Creatures you control have flying.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StudentOfElements,
    PrintedShape::StudentOfElements,
    &[
        Printed::StudentOfElements.abilities(&[Ability::triggered(&Trigger::state(
            &Condition::Is(Objects::This, Filter::Keywords(Keywords::FLYING)),
        ))
        .effect(&flip(this()))]),
        Printed::TobitaMasterOfWinds.abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        })]),
    ],
);
