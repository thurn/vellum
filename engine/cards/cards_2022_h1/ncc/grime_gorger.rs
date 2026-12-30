// Generated from the card store by `just card header`: notes go below the end marker.
//! Grime Gorger {2}{B}{G}
//! Creature — Horror, 3/3
//!
//! Menace
//! Whenever this creature attacks, exile up to one card of each card type from defending player's
//! graveyard. Put a +1/+1 counter on this creature for each card exiled this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimeGorger
    .keywords(Keywords::MENACE)
    .abilities(&[whenever_attacks(&sequence(&[
        exile_by_card_type(Players::DefendingPlayer, Zone::Graveyard),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&Objects::ExiledThisWay),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GORGER: &str = Card::GrimeGorger;
    const BEAR: &str = Prop::GreenCreature;
    const THOPTER: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        // Ornithopter is chosen as the artifact, which leaves the creature choice to the Bears.
        Scenario::new("Grime Gorger exiles one card for each card type it chooses")
            .battlefield(P0, &[GORGER])
            .graveyard(P1, &[THOPTER, BEAR, BEAR, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GORGER),
                Resolve,
                ME.picks_up_to(THOPTER),
                ME.picks_up_to(BEAR),
                ME.picks_up_to(Card::Forest),
                THEM.has(Zone::Graveyard, BEAR, 1),
                ME.counters(GORGER, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("Grime Gorger may exile nothing of a card type")
            .battlefield(P0, &[GORGER])
            .graveyard(P1, &[BEAR, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GORGER),
                Resolve,
                ME.done_picking(),
                ME.picks_up_to(Card::Forest),
                THEM.has(Zone::Graveyard, BEAR, 1),
                ME.counters(GORGER, CounterKind::PlusOne, 1),
            ]),
    ];
}
