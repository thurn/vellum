// Generated from the card store by `just card header`: notes go below the end marker.
//! Whetstone {3}
//! Artifact
//!
//! {3}: Each player mills two cards.
// End of the generated card header.
// Provisional (unread 2e94d769a8f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whetstone
    .abilities(&[Ability::activated(Cost::mana(mana("{3}"))).effect(&mill(each_player(), 2))])
    .card();
