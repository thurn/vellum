// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Flux {2}{U}
//! Enchantment
//!
//! Other enchantments have "At the beginning of your upkeep, sacrifice this enchantment unless you
//! pay {2}."
// End of the generated card header.
// Provisional (unread ccec058d05ac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::AuraFlux
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::Types(Types::ENCHANTMENT))),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{2}"))),
        ])
        .card();
