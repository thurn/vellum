// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathlace {B}
//! Instant
//!
//! Target spell or permanent becomes black. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Phase draft c51d7755d715: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deathlace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::BLACK)],
            Duration::Indefinite,
        ))])
    .card();
