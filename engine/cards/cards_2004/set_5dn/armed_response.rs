// Generated from the card store by `just card header`: notes go below the end marker.
//! Armed Response {2}{W}
//! Instant
//!
//! Armed Response deals damage to target attacking creature equal to the number of Equipment you
//! control.
// End of the generated card header.
// Provisional (unread 53ec7a329c01, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmedResponse
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
