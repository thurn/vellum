// Generated from the card store by `just card header`: notes go below the end marker.
//! Twincast {U}{U}
//! Instant
//!
//! Copy target instant or sorcery spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread b00a5057811c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Twincast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&copy_spell(target()))])
    .card();
