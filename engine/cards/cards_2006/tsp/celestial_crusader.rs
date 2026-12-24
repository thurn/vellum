// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Crusader {2}{W}{W}
//! Creature — Spirit, 2/2
//!
//! Flash
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Flying
//! Other white creatures get +1/+1.
// End of the generated card header.
// Provisional (unread 0c1f1d36d00c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialCrusader
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::split_second(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
