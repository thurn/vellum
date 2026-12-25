// Generated from the card store by `just card header`: notes go below the end marker.
//! Steely Resolve {1}{G}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures of the chosen type have shroud. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Provisional (unread 9290c2677a35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelyResolve
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
