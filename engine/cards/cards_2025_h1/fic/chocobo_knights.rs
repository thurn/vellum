// Generated from the card store by `just card header`: notes go below the end marker.
//! Chocobo Knights {3}{W}
//! Creature — Human Knight, 3/3
//!
//! Whenever you attack, creatures you control with counters on them gain double strike until end of
//! turn.
// End of the generated card header.
// Provisional (unread 65ec1175245e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChocoboKnights
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
