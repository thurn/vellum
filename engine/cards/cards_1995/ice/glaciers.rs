// Generated from the card store by `just card header`: notes go below the end marker.
//! Glaciers {2}{W}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{U}.
//! All Mountains are Plains.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Glaciers
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{W}{U}"))),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::Subtype(Subtype::Mountain)),
                condition: None,
                modifications: &[Modification::SetLandTypes(BasicLandTypes::PLAINS)],
            }),
        ])
        .card();
