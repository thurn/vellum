// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge Boss {2}{B}{R}
//! Creature — Human Warrior, 3/4
//!
//! Whenever you sacrifice one or more other creatures, this creature deals 2 damage to each
//! opponent. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 6e9cd86e140e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgeBoss
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .batched()
        },
    )
    .triggers_once_each_turn()
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(2),
    })])
    .card();
