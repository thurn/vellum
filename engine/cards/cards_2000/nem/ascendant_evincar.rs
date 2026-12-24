// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascendant Evincar {4}{B}{B}
//! Legendary Creature — Phyrexian Vampire Noble, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Other black creatures get +1/+1.
//! Nonblack creatures get -1/-1.
// End of the generated card header.
// Provisional (unread d32eb12418e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendantEvincar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .card();
