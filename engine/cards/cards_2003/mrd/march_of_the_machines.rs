// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the Machines {3}{U}
//! Enchantment
//!
//! Each noncreature artifact is an artifact creature with power and toughness each equal to its
//! mana value. (Equipment that's a creature can't equip a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfTheMachines
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ])),
        condition: None,
        modifications: &[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(
                &Amount::ManaValue(Objects::Those),
                &Amount::ManaValue(Objects::Those),
            ),
        ],
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
