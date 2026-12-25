// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Flux {2}{U}
//! Enchantment
//!
//! All artifacts have "At the beginning of your upkeep, sacrifice this artifact unless you pay
//! {2}."
// End of the generated card header.
// Provisional (unread d8a18ba13c31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::EnergyFlux
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::ARTIFACT)),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{2}"))),
        ])
        .card();
