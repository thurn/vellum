// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychotic Haze {2}{B}{B}
//! Instant
//!
//! Psychotic Haze deals 1 damage to each creature and each player.
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 04e867af1463, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychoticHaze
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .card();
