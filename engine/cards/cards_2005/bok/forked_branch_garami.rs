// Generated from the card store by `just card header`: notes go below the end marker.
//! Forked-Branch Garami {3}{G}{G}
//! Creature — Spirit, 4/4
//!
//! Soulshift 4, soulshift 4 (When this creature dies, you may return up to two target Spirit cards
//! with mana value 4 or less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 7659ed0bd4fb, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForkedBranchGarami
    .abilities(&[Ability::soulshift(4), Ability::soulshift(4)])
    .card();
