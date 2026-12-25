// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault Plunderer {2}{B}
//! Creature — Human Rogue, 3/1
//!
//! When this creature enters, target player draws a card and loses 1 life.
// End of the generated card header.
// Provisional (unread 201f66e613e1, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultPlunderer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 1),
            lose_life(target_player(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
