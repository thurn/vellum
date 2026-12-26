// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Force {5}{R}{R}
//! Sorcery
//!
//! Each player sacrifices five lands of their choice. Destructive Force deals 5 damage to each
//! creature.
// End of the generated card header.
// Provisional (unread 0df2fb4711df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestructiveForce
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), Filter::Types(Types::LAND), 5),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(5),
        },
    ]))])
    .card();
