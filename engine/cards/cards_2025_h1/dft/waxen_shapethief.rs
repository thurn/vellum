// Generated from the card store by `just card header`: notes go below the end marker.
//! Waxen Shapethief {3}{U}
//! Creature — Shapeshifter, 0/0
//!
//! Flash
//! You may have this creature enter as a copy of an artifact or creature you control.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaxenShapethief
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
            None,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
