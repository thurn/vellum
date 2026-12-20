// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtlace {U}
//! Instant
//!
//! Target spell or permanent becomes blue. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Phase draft 35c5c0389b76: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtlace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::BLUE)],
            Duration::Indefinite,
        ))])
    .card();
