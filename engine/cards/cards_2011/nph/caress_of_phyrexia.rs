// Generated from the card store by `just card header`: notes go below the end marker.
//! Caress of Phyrexia {3}{B}{B}
//! Sorcery
//!
//! Target player draws three cards, loses 3 life, and gets three poison counters.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaressOfPhyrexia
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 3),
            lose_life(target_player(), 3),
            add_player_counters(target_player(), CounterKind::Poison, 3),
        ]))])
    .card();
