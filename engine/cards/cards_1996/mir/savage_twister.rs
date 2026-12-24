// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Twister {X}{R}{G}
//! Sorcery
//!
//! Savage Twister deals X damage to each creature.
// End of the generated card header.
// Provisional (unread 628cc023290f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageTwister
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::X,
    })])
    .card();
