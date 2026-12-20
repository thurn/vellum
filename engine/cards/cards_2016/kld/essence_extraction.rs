// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Extraction {1}{B}{B}
//! Instant
//!
//! Essence Extraction deals 3 damage to target creature and you gain 3 life.
// End of the generated card header.
// Phase draft 7a8ec1a879a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceExtraction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            gain_life(you(), 3),
        ]))])
    .card();
