// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomskar Titan {4}{R}{R}
//! Creature — Giant Berserker, 4/4
//!
//! When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.
//! Foretell {4}{R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 4044057a86b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomskarTitan
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{4}{R}"))])
    .card();
