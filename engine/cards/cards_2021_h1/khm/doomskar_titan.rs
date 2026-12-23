// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomskar Titan {4}{R}{R}
//! Creature — Giant Berserker, 4/4
//!
//! When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.
//! Foretell {4}{R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft 4044057a86b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
