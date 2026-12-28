// Generated from the card store by `just card header`: notes go below the end marker.
//! Lasting Tarfire {1}{R}
//! Enchantment
//!
//! At the beginning of each end step, if you put a counter on a creature this turn, this
//! enchantment deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE: Filter = creature();

pub static CARD: CardDef = Printed::LastingTarfire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::PutCounterOnThisTurn(Players::You, &A_CREATURE))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
