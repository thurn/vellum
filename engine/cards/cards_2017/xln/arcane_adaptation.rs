// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Adaptation {2}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures you control are the chosen type in addition to their other types. The same is true for
//! creature spells you control and creature cards you own that aren't on the battlefield.
// End of the generated card header.
// Provisional (unread 3f865ecd80b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneAdaptation
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
    ])
    .card();
