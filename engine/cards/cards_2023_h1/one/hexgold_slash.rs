// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexgold Slash {R}
//! Instant
//!
//! Hexgold Slash deals 2 damage to target creature. If that creature has toxic, Hexgold Slash deals
//! 4 damage to that creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexgoldSlash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::WithToxic),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .card();
