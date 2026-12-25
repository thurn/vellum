// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Drain {X}{U}{B}
//! Sorcery
//!
//! Target player mills X cards and you gain X life.
// End of the generated card header.
// Provisional (unread 0244f0ecaca2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicDrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Mill {
                player: target_player(),
                count: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
