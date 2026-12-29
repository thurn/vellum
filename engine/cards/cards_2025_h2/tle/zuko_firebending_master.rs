// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko, Firebending Master {1}{R}
//! Legendary Creature — Human Noble Ally, 2/2
//!
//! First strike
//! Firebending X, where X is the number of experience counters you have. (Whenever this creature
//! attacks, add X {R}. This mana lasts until end of combat.)
//! Whenever you cast a spell during combat, you get an experience counter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZukoFirebendingMaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::firebending(&firebending_mana(Amount::PlayerCounters(
            Players::You,
            CounterKind::Experience,
        ))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            })
            .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZUKO: &str = Card::ZukoFirebendingMaster;
    const FLASH: &str = Prop::FlashCreature;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("casting during combat grants experience and scales firebending")
            .battlefield(P0, &[ZUKO, Card::Swamp, Card::Plains, Card::Forest])
            .hand(P0, &[FLASH])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(FLASH),
                Resolve,
                ME.player_counters(CounterKind::Experience, 1),
                Resolve,
                ME.passes(),
                ME.attacks_with(ZUKO),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 1),
            ]),
        Scenario::new("casting outside combat grants no experience counter")
            .battlefield(P0, &[ZUKO, Card::Forest, Card::Plains])
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                ME.player_counters(CounterKind::Experience, 0),
            ]),
    ];
}
