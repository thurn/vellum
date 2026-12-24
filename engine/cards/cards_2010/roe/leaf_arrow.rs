// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaf Arrow {G}
//! Instant
//!
//! Leaf Arrow deals 3 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread aeb23b847396, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeafArrow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
