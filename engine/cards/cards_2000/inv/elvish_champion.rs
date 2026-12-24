// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Champion {1}{G}{G}
//! Creature — Elf, 2/2
//!
//! Other Elf creatures get +1/+1 and have forestwalk. (They can't be blocked as long as defending
//! player controls a Forest.)
// End of the generated card header.
// Provisional (unread 6e85503882f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishChampion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Elf),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FORESTWALK),
        ],
    })])
    .card();
