// Generated from the card store by `just card header`: notes go below the end marker.
//! Stick Together {3}{W}{W}
//! Sorcery
//!
//! Each player chooses a party from among creatures they control, then sacrifices the rest. (To
//! choose a party, choose up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StickTogether
    .abilities(&[Ability::spell().effect(&choose_party_and_sacrifice_rest(Players::EachPlayer))])
    .card();
