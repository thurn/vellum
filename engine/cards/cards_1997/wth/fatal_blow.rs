// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Blow {B}
//! Instant
//!
//! Destroy target creature that was dealt damage this turn. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 4802e8474c4f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalBlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
