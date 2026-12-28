// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Pals {2}{B/G}{B/G}
//! Creature — Human Ooze Mutant, 3/3
//!
//! Deathtouch
//! Disappear — This creature enters with two +1/+1 counters on it if a permanent left the
//! battlefield under your control this turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PALS: &str = Card::PutridPals;

    const BASE: Scenario = Scenario::new("")
        .interaction(&[Card::StripMine])
        .hand(P0, &[PALS])
        .battlefield(P0, &[Card::Forest, Card::Swamp, Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Putrid Pals enters as a 5/5 when a land is destroyed in response")
            .battlefield(P1, &[Card::StripMine])
            .actions(&[
                ME.casts(PALS),
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Forest),
                Resolve,
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.counters(PALS, CounterKind::PlusOne, 2),
                ME.pt(PALS, 5, 5),
            ]),
        BASE.titled("Putrid Pals enters as a 3/3 when only opposing lands leave")
            .battlefield(P1, &[Card::StripMine, Card::Island])
            .actions(&[
                ME.casts(PALS),
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Island),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Island, 1),
                ME.counters(PALS, CounterKind::PlusOne, 0),
                ME.pt(PALS, 3, 3),
            ]),
    ];
}
