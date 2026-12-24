// Generated from the card store by `just card header`: notes go below the end marker.
//! Congregate {3}{W}
//! Instant
//!
//! Target player gains 2 life for each creature on the battlefield.
// End of the generated card header.
// Provisional (unread 8ca4f6c602af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Congregate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::GainLife {
            player: target_player(),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
            ),
        })])
    .card();
