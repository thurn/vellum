// Generated from the card store by `just card header`: notes go below the end marker.
//! Identity Crisis {2}{W}{W}{B}{B}
//! Sorcery
//!
//! Exile all cards from target player's hand and graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdentityCrisis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&exile(Objects::And(
            &hand_of(&target_player()),
            &graveyard_of(&target_player()),
        )))])
    .card();
