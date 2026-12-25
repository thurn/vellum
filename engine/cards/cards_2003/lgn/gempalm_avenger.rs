// Generated from the card store by `just card header`: notes go below the end marker.
//! Gempalm Avenger {5}{W}
//! Creature — Human Soldier, 3/5
//!
//! Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
//! When you cycle this card, Soldier creatures get +1/+1 and gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread e388feed529a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GempalmAvenger
    .abilities(&[
        Ability::cycling(mana("{2}{W}")),
        Ability::when_cycled(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Soldier),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
