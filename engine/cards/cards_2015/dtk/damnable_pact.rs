// Generated from the card store by `just card header`: notes go below the end marker.
//! Damnable Pact {X}{B}{B}
//! Sorcery
//!
//! Target player draws X cards and loses X life.
// End of the generated card header.
// Provisional (unread 9c97f28c1016, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DamnablePact
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::X,
            },
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::X,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
