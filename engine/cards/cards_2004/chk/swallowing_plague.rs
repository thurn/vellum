// Generated from the card store by `just card header`: notes go below the end marker.
//! Swallowing Plague {X}{B}{B}
//! Sorcery — Arcane
//!
//! Swallowing Plague deals X damage to target creature and you gain X life.
// End of the generated card header.
// Phase draft 421ebe0f53f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwallowingPlague
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .card();
