// Generated from the card store by `just card header`: notes go below the end marker.
//! Kataki, War's Wage {1}{W}
//! Legendary Creature — Spirit, 2/1
//!
//! All artifacts have "At the beginning of your upkeep, sacrifice this artifact unless you pay
//! {1}."
// End of the generated card header.
// Provisional (unread be19c5b5dc58, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KatakiWarsWage
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::ARTIFACT)),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}"))),
        ])
        .card();
