// Generated from the card store by `just card header`: notes go below the end marker.
//! Sengir, the Dark Baron {4}{B}{B}
//! Legendary Creature — Vampire Noble, 4/4
//!
//! Flying
//! Whenever another creature dies, put two +1/+1 counters on Sengir.
//! Whenever another player loses the game, you gain life equal to that player's life total as the
//! turn began.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SengirTheDarkBaron
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        Ability::triggered(&Trigger::player_loses(Players::EachOpponent)).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::LifeAsTurnBegan(Players::ThatPlayer),
            },
        ),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENGIR: &str = Card::SengirTheDarkBaron;

    pub const SCENARIOS: &[Scenario] = &[
        // Two players lose to one Earthquake, which misses the flying Sengir. Each had 2 life
        // as the turn began, and Sengir's controller paid 2 damage.
        Scenario::new("Sengir gains the life each lost player had as the turn began")
            .seats(4)
            .interaction(&[Card::Earthquake])
            .at(1, P0, TurnStep::PostcombatMain)
            .life(P1, 2)
            .life(P2, 2)
            .battlefield(
                P0,
                &[SENGIR, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[Card::Earthquake])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .library(P2, &[Card::Island, Card::Island])
            .library(P3, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(5, TurnStep::PrecombatMain),
                ME.casts(Card::Earthquake),
                ME.x(2),
                Resolve,
                Action::order_trigger(P0, SENGIR, 1),
                Resolve,
                Resolve,
                ME.life(22),
            ]),
    ];
}
