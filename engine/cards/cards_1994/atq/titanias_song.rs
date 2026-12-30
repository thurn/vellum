// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania's Song {3}{G}
//! Enchantment
//!
//! Each noncreature artifact loses all abilities and becomes an artifact creature with power and
//! toughness each equal to its mana value. If this enchantment leaves the battlefield, this effect
//! continues until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniasSong
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ])),
        condition: None,
        modifications: &[
            Modification::LoseAllAbilities,
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(
                &Amount::ManaValue(Objects::Those),
                &Amount::ManaValue(Objects::Those),
            ),
        ],
    })
    .lingering()])
    .card();
