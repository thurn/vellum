// Generated from the card store by `just card header`: notes go below the end marker.
//! Cover of Darkness {1}{B}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures of the chosen type have fear. (They can't be blocked except by artifact creatures
//! and/or black creatures.)
// End of the generated card header.
// Provisional (unread db0566cfb9a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoverOfDarkness
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
    ])
    .card();
