// Generated from the card store by `just card header`: notes go below the end marker.
//! Rottenheart Ghoul {3}{B}
//! Creature — Zombie, 2/4
//!
//! When this creature dies, target player discards a card.
// End of the generated card header.
// Provisional (unread 64dc4652a3eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottenheartGhoul
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .card();
