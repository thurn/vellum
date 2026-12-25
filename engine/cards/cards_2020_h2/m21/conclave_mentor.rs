// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Mentor {G}{W}
//! Creature — Centaur Cleric, 2/2
//!
//! If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1
//! counters are put on that creature instead.
//! When this creature dies, you gain life equal to its power.
// End of the generated card header.
// Provisional (unread 574cf7bd0323, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConclaveMentor
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
