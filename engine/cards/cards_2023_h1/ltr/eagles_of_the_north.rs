// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagles of the North {5}{W}
//! Creature — Bird Soldier, 3/3
//!
//! Flying
//! When this creature enters, creatures you control get +1/+0 and gain first strike until end of
//! turn.
//! Plainscycling {1} ({1}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 49654a12aeee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EaglesOfTheNorth
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::typecycling(
            mana("{1}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();
