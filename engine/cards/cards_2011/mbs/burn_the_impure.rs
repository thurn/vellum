// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn the Impure {1}{R}
//! Instant
//!
//! Burn the Impure deals 3 damage to target creature. If that creature has infect, Burn the Impure
//! deals 3 damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INFECT_TOO: Effect = if_then(
    Condition::Is(target(), Filter::Keywords(Keywords::INFECT)),
    &Effect::DealDamage {
        to: Recipients::Players(controller_of(target())),
        amount: Amount::Fixed(3),
    },
);

pub static CARD: CardDef = Printed::BurnTheImpure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            INFECT_TOO,
        ]))])
    .card();
