// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Tabernacle {3}{W}
//! Creature — Human Wizard, 2/6
//!
//! All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay
//! {1}."
// End of the generated card header.
// Provisional (unread 565fc1b860fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MagusOfTheTabernacle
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
