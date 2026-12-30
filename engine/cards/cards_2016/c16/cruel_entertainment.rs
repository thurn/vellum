// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Entertainment {6}{B}
//! Sorcery
//!
//! Choose target player and another target player. The first player controls the second player
//! during the second player's next turn, and the second player controls the first player during the
//! first player's next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelEntertainment
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::player(), TargetSpec::player().distinct()])
        .effect(&sequence(&[
            controls_next_turn(target_player(), nth_target_player(1)),
            controls_next_turn(nth_target_player(1), target_player()),
        ]))])
    .card();
