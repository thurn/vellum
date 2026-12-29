// Generated from the card store by `just card header`: notes go below the end marker.
//! Mathemagics {X}{X}{U}{U}
//! Sorcery
//!
//! Target player draws 2ˣ cards. (2⁰ = 1, 2¹ = 2, 2² = 4, 2³ = 8, 2⁴ = 16, 2⁵ = 32, and so on.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mathemagics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Draw {
            player: target_player(),
            count: Amount::TwoToTheX,
        })])
    .card();
