// Generated from the card store by `just card header`: notes go below the end marker.
//! Conspiracy {3}{B}{B}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures you control are the chosen type. The same is true for creature spells you control and
//! creature cards you own that aren't on the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Conspiracy
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[creature(), yours()])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
