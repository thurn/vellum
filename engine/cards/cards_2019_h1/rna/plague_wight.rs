// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Wight {1}{B}
//! Creature — Zombie, 2/1
//!
//! Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 214b81a46f84, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueWight
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
