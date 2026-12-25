// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Retribution {1}{W}
//! Instant
//!
//! Divine Retribution deals damage to target attacking creature equal to the number of attacking
//! creatures.
// End of the generated card header.
// Provisional (unread 037fcb575a03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineRetribution
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
        })])
    .card();
