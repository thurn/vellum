// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadpool, Trading Card {2}{B}{R}
//! Legendary Creature — Mutant Mercenary Hero, 5/3
//!
//! As Deadpool enters, you may exchange his text box and another creature's.
//! At the beginning of your upkeep, you lose 3 life.
//! {3}, Sacrifice this creature: Each other player draws a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadpoolTradingCard
    .abilities(&[
        Ability::replacing(&Replacement::exchange_rules_text_as_enters(&Filter::Types(
            Types::CREATURE,
        ))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 3)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE]))
            .effect(&draw(Players::EachOther(&Players::You), 1)),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEADPOOL: &str = Card::DeadpoolTradingCard;
    const TIM: &str = Card::ProdigalSorcerer;

    /// Player 0 can cast Deadpool while player 1 controls a creature with an activated ability.
    const fn entering(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[TIM])
            .hand(P0, &[DEADPOOL])
            .battlefield(
                P0,
                &[Card::Swamp, Card::Swamp, Card::Mountain, Card::Mountain],
            )
            .library(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[TIM, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Each creature keeps its name, power and toughness. The upkeep trigger is now one of the
        // creature with Deadpool's text, for its controller.
        entering("Deadpool gives his text box to another player's creature").actions(&[
            ME.casts(DEADPOOL),
            Resolve,
            ME.picks_up_to(TIM),
            ME.pt(DEADPOOL, 5, 3),
            THEM.pt(TIM, 1, 1),
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.life(17),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.life(20),
            ME.can_activate(DEADPOOL, true),
        ]),
        entering("Deadpool keeps his text box if his controller declines").actions(&[
            ME.casts(DEADPOOL),
            Resolve,
            ME.done_picking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(20),
            THEM.can_activate(TIM, true),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.life(17),
        ]),
        // The exchange doesn't end as Deadpool leaves.
        entering("A creature keeps Deadpool's text box once Deadpool has left").actions(&[
            ME.casts(DEADPOOL),
            Resolve,
            ME.picks_up_to(TIM),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(17),
            THEM.casts(Prop::Removal),
            Resolve,
            ME.has(Zone::Hand, DEADPOOL, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.life(14),
        ]),
        // With three opponents each of them draws, and the player who sacrificed him does not.
        Scenario::new("Deadpool is sacrificed for each other player to draw a card")
            .seats(4)
            .battlefield(P0, &[DEADPOOL, Card::Swamp, Card::Swamp, Card::Swamp])
            .library(P0, &[Card::Swamp; 2])
            .library(P1, &[Card::Island; 2])
            .library(P2, &[Card::Island; 2])
            .library(P3, &[Card::Island; 2])
            .actions(&[
                ME.activates(DEADPOOL, 2),
                Resolve,
                ME.has(Zone::Graveyard, DEADPOOL, 1),
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Hand, 1),
                Player(P2).has_cards(Zone::Hand, 1),
                Player(P3).has_cards(Zone::Hand, 1),
            ]),
    ];
}
