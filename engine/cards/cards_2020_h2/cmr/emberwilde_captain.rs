// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberwilde Captain {3}{R}
//! Creature — Djinn Pirate, 4/2
//!
//! When this creature enters, you become the monarch.
//! Whenever an opponent attacks you while you're the monarch, this creature deals damage to that
//! player equal to the number of cards in their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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
