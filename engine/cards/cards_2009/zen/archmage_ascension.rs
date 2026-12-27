// Generated from the card store by `just card header`: notes go below the end marker.
//! Archmage Ascension {2}{U}
//! Enchantment
//!
//! At the beginning of each end step, if you drew two or more cards this turn, you may put a quest
//! counter on this enchantment.
//! As long as this enchantment has six or more quest counters on it, if you would draw a card, you
//! may instead search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchmageAscension
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::replacing(&Replacement::may_replace_draws(Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ))
            .effect(&search(you(), Filter::Any, Found::ToHand)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASCENSION: &str = Card::ArchmageAscension;
    const ARMED: Permanent = Permanent::new(ASCENSION).counters(CounterKind::Quest, 6);
    const DRAW: &str = Card::Divination;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Archmage Ascension with five quest counters leaves draws alone")
            .interaction(&[DRAW])
            .permanents(
                P0,
                &[Permanent::new(ASCENSION).counters(CounterKind::Quest, 5)],
            )
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[DRAW])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(DRAW),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 2),
                ME.has_cards(Zone::Library, 1),
            ]),
        // CR 614.11a: each of the two draws is replaced, or not, on its own.
        Scenario::new("Archmage Ascension offers a search for each draw")
            .interaction(&[DRAW])
            .permanents(P0, &[ARMED])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[DRAW])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(DRAW),
                Resolve,
                ME.yes(),
                ME.picks(Card::Plains),
                ME.no(),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        Scenario::new("Declining one Archmage Ascension offers the other")
            .interaction(&[DRAW])
            .permanents(P0, &[ARMED, ARMED])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[DRAW])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(DRAW),
                Resolve,
                ME.no(),
                ME.yes(),
                ME.picks(Card::Plains),
                ME.no(),
                ME.no(),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        // CR 614.11: the replacement applies although there is no card to draw, so no draw
        // from an empty library loses the game.
        Scenario::new("Archmage Ascension replaces draws from an empty library")
            .interaction(&[DRAW])
            .permanents(P0, &[ARMED])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[DRAW])
            .library(P0, &[])
            .actions(&[
                ME.casts(DRAW),
                Resolve,
                ME.yes(),
                ME.yes(),
                ME.has_cards(Zone::Hand, 0),
                ME.life(20),
                ME.controls(ASCENSION, 1),
            ]),
    ];
}
