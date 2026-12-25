// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain Reaction {2}{R}{R}
//! Sorcery
//!
//! Chain Reaction deals X damage to each creature, where X is the number of creatures on the
//! battlefield.
// End of the generated card header.
// Provisional (unread ee92f32f3716, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainReaction
    .abilities(&[Ability::spell().where_x().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
    })])
    .card();
