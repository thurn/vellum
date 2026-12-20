// Generated from the card store by `just card header`: notes go below the end marker.
//! Purelace {W}
//! Instant
//!
//! Target spell or permanent becomes white. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Phase draft 2606092eb2df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Purelace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::WHITE)],
            Duration::Indefinite,
        ))])
    .card();
