// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaxmanta {1}{U}
//! Creature — Beast, 2/2
//!
//! Flash
//! When this creature enters, creatures you control gain shroud until end of turn. (They can't be
//! the targets of spells or abilities.)
//! When this creature enters, sacrifice it unless {G} was spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plaxmanta
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
        when_enters(&if_then(
            Condition::Not(&Condition::SpentMana(mana("{G}"))),
            &sacrifice(this()),
        )),
    ])
    .card();
