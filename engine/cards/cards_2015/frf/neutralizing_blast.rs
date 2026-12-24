// Generated from the card store by `just card header`: notes go below the end marker.
//! Neutralizing Blast {1}{U}
//! Instant
//!
//! Counter target multicolored spell.
// End of the generated card header.
// Provisional (unread 501bf371fea1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeutralizingBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Multicolored))
        .effect(&counter(target()))])
    .card();
