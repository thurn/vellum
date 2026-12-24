// Generated from the card store by `just card header`: notes go below the end marker.
//! Pendrell Mists {3}{U}
//! Enchantment
//!
//! All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay
//! {1}."
// End of the generated card header.
// Provisional (unread 7fceb341dc48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PendrellMists
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}"))),
        ])
        .card();
