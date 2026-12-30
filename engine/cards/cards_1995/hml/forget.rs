// Generated from the card store by `just card header`: notes go below the end marker.
//! Forget {U}{U}
//! Sorcery
//!
//! Target player discards two cards, then draws as many cards as they discarded this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Forget
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Discard {
                player: target_player(),
                count: Amount::Fixed(2),
            },
            Effect::Draw {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))])
    .card();
