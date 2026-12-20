// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaoslace {R}
//! Instant
//!
//! Target spell or permanent becomes red. (Its mana symbols remain unchanged.)
// End of the generated card header.
// Phase draft 381dc5e01cf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chaoslace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::RED)],
            Duration::Indefinite,
        ))])
    .card();
