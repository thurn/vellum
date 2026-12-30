// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Ambition {2}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, each opponent loses 3 life unless they discard a card. If
//! you're the monarch, instead each opponent loses 6 life unless they discard two cards.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static DISCARD_ONE: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static DISCARD_TWO: [CostPart; 1] = [CostPart::Chosen(
    CostAction::Discard,
    Chosen {
        zone: Zone::Hand,
        filter: Filter::Any,
        other: false,
        measure: Measure::Count(2),
    },
)];

pub static CARD: CardDef = Printed::CourtOfAmbition
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Holds(Players::You, PlayerDesignation::Monarch),
            &for_each_player(
                each_opponent(),
                &unless(
                    &lose_life(that_player(), 6),
                    that_player(),
                    Cost::of_parts(&DISCARD_TWO),
                ),
            ),
            &for_each_player(
                each_opponent(),
                &unless(
                    &lose_life(that_player(), 3),
                    that_player(),
                    Cost::of_parts(&DISCARD_ONE),
                ),
            ),
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COURT: &str = Card::CourtOfAmbition;
    const FIRST: &str = Card::HillGiant;
    const SECOND: &str = Card::Mountain;

    /// The Court is cast, so its controller is the monarch at their next upkeep.
    const fn monarch(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[COURT])
            .battlefield(P0, &[Card::Swamp; 4])
            .library(P0, &[Card::Swamp; 4])
            .library(P1, &[Card::Island; 4])
    }

    /// The Court starts on the battlefield, so nobody is the monarch.
    const fn no_monarch(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[COURT])
            .library(P0, &[Card::Swamp; 4])
            .library(P1, &[Card::Island; 4])
            .hand(P1, &[FIRST])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The opposing monarch's Court asks you to discard two cards or lose 6 life")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[COURT])
            .battlefield(P1, &[Card::Swamp; 4])
            .hand(P0, &[FIRST, SECOND, Card::Swamp])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Swamp; 4])
            .actions(&[
                THEM.casts(COURT),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::End),
                Resolve,
                advance_to(4, TurnStep::Upkeep),
                stack(1),
            ]),
        Scenario::new("An opposing Court asks you to discard a card or lose 3 life")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[COURT])
            .hand(P0, &[FIRST, SECOND])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Swamp; 4])
            .actions(&[advance_to(4, TurnStep::Upkeep), stack(1)]),
        monarch("The monarch's opponent discards two cards and keeps their life")
            .hand(P1, &[FIRST, SECOND])
            .actions(&[
                ME.casts(COURT),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                THEM.picks(FIRST),
                THEM.picks(SECOND),
                THEM.has(Zone::Graveyard, FIRST, 1),
                THEM.has(Zone::Graveyard, SECOND, 1),
                THEM.life(20),
            ]),
        monarch("The monarch's opponent declines to discard and loses 6 life")
            .hand(P1, &[FIRST, SECOND])
            .actions(&[
                ME.casts(COURT),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Hand, FIRST, 1),
                THEM.life(14),
            ]),
        monarch("The monarch's opponent with one card isn't asked and loses 6 life")
            .actions(&[
                ME.casts(COURT),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                THEM.has_cards(Zone::Hand, 1),
                THEM.life(14),
            ]),
        monarch("Each of the monarch's two opponents answers in turn order")
            .seats(3)
            .hand(P1, &[FIRST, Card::Plains])
            .hand(P2, &[SECOND, Card::Swamp])
            .library(P2, &[Card::Plains; 4])
            .actions(&[
                ME.casts(COURT),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                Player(P2).yes(),
                Player(P2).picks(SECOND),
                Player(P2).picks(Card::Swamp),
                THEM.life(14),
                Player(P2).life(20),
            ]),
        Scenario::new("The opposing monarch's Court asks you to discard two cards")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[COURT])
            .battlefield(P1, &[Card::Swamp; 4])
            .hand(P0, &[FIRST, SECOND, Card::Swamp])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Swamp; 4])
            .actions(&[
                THEM.casts(COURT),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::End),
                Resolve,
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.picks(FIRST),
                ME.picks(SECOND),
                ME.life(20),
            ]),
        no_monarch("Without the monarch, discarding one card keeps the opponent's life").actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.yes(),
            THEM.picks(FIRST),
            THEM.has(Zone::Graveyard, FIRST, 1),
            THEM.life(20),
        ]),
        no_monarch("Without the monarch, an opponent who declines loses 3 life").actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.no(),
            THEM.has(Zone::Hand, FIRST, 1),
            THEM.life(17),
        ]),
    ];
}
