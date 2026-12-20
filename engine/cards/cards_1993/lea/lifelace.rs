// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifelace {G}
//! Instant
//!
//! Target spell or permanent becomes green. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Phase draft 8bd6faf5c3be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifelace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::GREEN)],
            Duration::Indefinite,
        ))])
    .card();
