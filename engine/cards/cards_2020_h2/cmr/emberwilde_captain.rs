// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberwilde Captain {3}{R}
//! Creature — Djinn Pirate, 4/2
//!
//! When this creature enters, you become the monarch.
//! Whenever an opponent attacks you while you're the monarch, this creature deals damage to that
//! player equal to the number of cards in their hand.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever an opponent attacks you".
const ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachOpponent, Filter::Any, Declared::ANY.at_you());

pub static CARD: CardDef = Printed::EmberwildeCaptain
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&ATTACKS_YOU)
            .triggers_while(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::Count(&hand_of(&Players::ThatPlayer)),
            }),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAPTAIN: &str = Card::EmberwildeCaptain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opponent who attacks the monarch is dealt damage for each card in hand")
            .hand(P0, &[CAPTAIN])
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P1, &[Card::HillGiant, Card::Island])
            .library(P0, &[Card::Mountain; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(CAPTAIN),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                THEM.life(17),
                THEM.has_cards(Zone::Hand, 3),
            ]),
        Scenario::new("An attack on a player who isn't the monarch deals no damage")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[CAPTAIN])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P1, &[Card::HillGiant, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                stack(0),
                THEM.life(20),
            ]),
    ];
}
