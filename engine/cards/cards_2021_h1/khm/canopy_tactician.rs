// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Tactician {3}{G}
//! Creature — Elf Warrior, 3/3
//!
//! Other Elves you control get +1/+1.
//! {T}: Add {G}{G}{G}.
// End of the generated card header.
// Provisional (unread 92710aba1707, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyTactician
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 3)),
    ])
    .card();
