// Generated from the card store by `just card header`: notes go below the end marker.
//! Impulsive Maneuvers {2}{R}{R}
//! Enchantment
//!
//! Whenever a creature attacks, flip a coin. If you win the flip, the next time that creature would
//! deal combat damage this turn, it deals double that damage instead. If you lose the flip, the
//! next time that creature would deal combat damage this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpulsiveManeuvers
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sequence(&[
        flip_coin(you()),
        if_else(
            if_you_win_the_flip(),
            &multiply_next_combat_damage(that_card(), 2),
            &prevent_next_combat_damage_by(that_card()),
        ),
    ]))])
    .card();
