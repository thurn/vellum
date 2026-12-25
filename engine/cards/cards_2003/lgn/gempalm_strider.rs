// Generated from the card store by `just card header`: notes go below the end marker.
//! Gempalm Strider {1}{G}
//! Creature — Elf, 2/2
//!
//! Cycling {2}{G}{G} ({2}{G}{G}, Discard this card: Draw a card.)
//! When you cycle this card, Elf creatures get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread d68339de39de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GempalmStrider
    .abilities(&[
        Ability::cycling(mana("{2}{G}{G}")),
        Ability::when_cycled(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Elf),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
