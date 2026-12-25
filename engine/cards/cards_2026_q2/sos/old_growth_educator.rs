// Generated from the card store by `just card header`: notes go below the end marker.
//! Old-Growth Educator {2}{B}{G}
//! Creature — Treefolk Druid, 4/4
//!
//! Reach, vigilance
//! Infusion — When this creature enters, put two +1/+1 counters on it if you gained life this turn.
// End of the generated card header.
// Provisional (unread 9281d35b9cb3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OldGrowthEducator
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&if_then(
        Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &add_counters(this(), CounterKind::PlusOne, 2),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Infusion")])
    .card();
