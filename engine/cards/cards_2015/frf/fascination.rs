// Generated from the card store by `just card header`: notes go below the end marker.
//! Fascination {X}{U}{U}
//! Sorcery
//!
//! Choose one —
//! • Each player draws X cards.
//! • Each player mills X cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fascination
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Draw {
                player: each_player(),
                count: Amount::X,
            },
            &[],
        ),
        Mode::new(
            &Effect::Mill {
                player: each_player(),
                count: Amount::X,
            },
            &[],
        ),
    ]))])
    .card();
