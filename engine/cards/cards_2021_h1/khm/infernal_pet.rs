// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Pet {2}{B}
//! Creature — Imp, 2/2
//!
//! Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and it gains
//! flying until end of turn.
// End of the generated card header.
// Provisional (unread daa579d21f0a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalPet
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
