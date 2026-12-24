// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Pals {2}{B/G}{B/G}
//! Creature — Human Ooze Mutant, 3/3
//!
//! Deathtouch
//! Disappear — This creature enters with two +1/+1 counters on it if a permanent left the
//! battlefield under your control this turn.
// End of the generated card header.
// Provisional (unread 49b482b25c8f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutridPals
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Disappear")])
    .card();
