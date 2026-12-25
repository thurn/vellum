// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravetiller Wurm {5}{G}
//! Creature — Wurm, 4/4
//!
//! Trample
//! Morbid — This creature enters with four +1/+1 counters on it if a creature died this turn.
// End of the generated card header.
// Provisional (unread 91db8c59eead, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravetillerWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(4),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
