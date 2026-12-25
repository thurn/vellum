// Generated from the card store by `just card header`: notes go below the end marker.
//! Sublime Archangel {2}{W}{W}
//! Creature — Angel, 4/3
//!
//! Flying
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Other creatures you control have exalted. (If a creature has multiple instances of exalted, each
//! triggers separately.)
// End of the generated card header.
// Provisional (unread 44413abb6528, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SublimeArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::exalted(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::exalted()])
    .card();
