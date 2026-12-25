// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault Plunderer {2}{B}
//! Creature — Human Rogue, 3/1
//!
//! When this creature enters, target player draws a card and loses 1 life.
// End of the generated card header.
// Provisional (unread 654000a91529, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultPlunderer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 1),
            lose_life(target_player(), 1),
        ]))])
    .card();
