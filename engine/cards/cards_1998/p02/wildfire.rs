// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire {4}{R}{R}
//! Sorcery
//!
//! Each player sacrifices four lands of their choice. Wildfire deals 4 damage to each creature.
// End of the generated card header.
// Provisional (unread bdc2fca17b24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wildfire
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), Filter::Types(Types::LAND), 4),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(4),
        },
    ]))])
    .card();
