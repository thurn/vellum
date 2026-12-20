// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharika's Cure {B}{B}
//! Instant
//!
//! Pharika's Cure deals 2 damage to target creature and you gain 2 life.
// End of the generated card header.
// Phase draft a273aac4faeb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharikasCure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            gain_life(you(), 2),
        ]))])
    .card();
