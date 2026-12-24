// Generated from the card store by `just card header`: notes go below the end marker.
//! Evincar's Justice {2}{B}{B}
//! Sorcery
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Evincar's Justice deals 2 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 3bc87ea2c11b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvincarsJustice
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
