// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Plague {3}{B}{B}
//! Sorcery
//!
//! Dakmor Plague deals 3 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread fc740bf92719, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorPlague
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(3),
    })])
    .card();
