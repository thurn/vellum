// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Inferno {3}{R}{R}
//! Enchantment
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! As this enchantment enters, choose a creature type.
//! Double all damage that sources you control of the chosen type would deal.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveInferno
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::replacing(&damage_times(
            &const {
                DamageMatch {
                    source: Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Chosen(ChosenKind::CreatureType),
                    ]),
                    to: None,
                    combat: None,
                }
            },
            2,
        )),
    ])
    .wordings(&[Wording::of(1).says_double_all()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
