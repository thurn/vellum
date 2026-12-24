// Generated from the card store by `just card header`: notes go below the end marker.
//! Onyx Goblet {2}{B}
//! Artifact
//!
//! {T}: Target player loses 1 life.
// End of the generated card header.
// Provisional (unread 567582e72e96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnyxGoblet
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 1))])
    .card();
