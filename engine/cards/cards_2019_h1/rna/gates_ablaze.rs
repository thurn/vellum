// Generated from the card store by `just card header`: notes go below the end marker.
//! Gates Ablaze {2}{R}
//! Sorcery
//!
//! Gates Ablaze deals X damage to each creature, where X is the number of Gates you control.
// End of the generated card header.
// Provisional (unread dec2b4445406, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatesAblaze
    .abilities(&[Ability::spell().where_x().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Gate),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
