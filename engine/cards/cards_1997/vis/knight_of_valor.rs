// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Valor {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {1}{W}: Each creature without flanking blocking this creature gets -1/-1 until end of turn.
//! Activate only once each turn.
// End of the generated card header.
// Provisional (unread 292c96324936, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfValor
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .once_each_turn()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLANKING)),
                    Filter::InCombatWith(CombatSide::Blocking, &this()),
                ])),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::flanking(),
    ])
    .card();
