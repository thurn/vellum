// Generated from the card store by `just card header`: notes go below the end marker.
//! Somberwald Spider {4}{G}
//! Creature — Spider, 2/4
//!
//! Reach (This creature can block creatures with flying.)
//! Morbid — This creature enters with two +1/+1 counters on it if a creature died this turn.
// End of the generated card header.
// Provisional (unread 4f926860472e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomberwaldSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
