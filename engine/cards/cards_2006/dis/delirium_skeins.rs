// Generated from the card store by `just card header`: notes go below the end marker.
//! Delirium Skeins {2}{B}
//! Sorcery
//!
//! Each player discards three cards.
// End of the generated card header.
// Provisional (unread eae037cc74fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeliriumSkeins
    .abilities(&[Ability::spell().effect(&discard(each_player(), 3))])
    .card();
