// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunken City {U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}.
//! Blue creatures get +1/+1.
// End of the generated card header.
// Provisional (unread 990785b1aee5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::SunkenCity
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{U}{U}"))),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLUE),
                ])),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
        ])
        .card();
