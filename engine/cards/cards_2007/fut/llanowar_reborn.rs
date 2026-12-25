// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Reborn
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! Graft 1 (This land enters with a +1/+1 counter on it. Whenever a creature enters, you may move a
//! +1/+1 counter from this land onto it.)
// End of the generated card header.
// Provisional (unread 8637bafe1d7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarReborn
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::graft(1),
        Ability::graft_move(),
    ])
    .card();
