// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall {2}{G}
//! Sorcery
//!
//! Squall deals 2 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 17d30d1f82cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Squall
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
