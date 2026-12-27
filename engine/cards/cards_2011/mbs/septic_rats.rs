// Generated from the card store by `just card header`: notes go below the end marker.
//! Septic Rats {1}{B}{B}
//! Creature — Phyrexian Rat, 2/2
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Whenever this creature attacks, if defending player is poisoned, it gets +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const POISONED: Condition = Condition::Compare(
    Amount::PlayerCounters(Players::DefendingPlayer, CounterKind::Poison),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SepticRats
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&POISONED)
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
