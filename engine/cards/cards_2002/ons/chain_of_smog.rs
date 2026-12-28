// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain of Smog {1}{B}
//! Sorcery
//!
//! Target player discards two cards. That player may copy this spell and may choose a new target
//! for that copy.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainOfSmog
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            may(
                target_player(),
                &copy_spell_for(target_player(), Objects::This),
            ),
        ]))])
    .card();
