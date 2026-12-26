// Generated from the card store by `just card header`: notes go below the end marker.
//! Eladamri, Lord of Leaves {G}{G}
//! Legendary Creature — Elf Warrior, 2/2
//!
//! Other Elf creatures have forestwalk. (They can't be blocked as long as defending player controls
//! a Forest.)
//! Other Elves have shroud. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Provisional (unread 53b2348bc67a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EladamriLordOfLeaves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FORESTWALK)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::Subtype(Subtype::Elf))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
