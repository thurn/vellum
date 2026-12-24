// Generated from the card store by `just card header`: notes go below the end marker.
//! Swallowing Plague {X}{B}{B}
//! Sorcery — Arcane
//!
//! Swallowing Plague deals X damage to target creature and you gain X life.
// End of the generated card header.
// Provisional (unread 421ebe0f53f8, rulings, ui): `just set debt` says what is left to settle.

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
