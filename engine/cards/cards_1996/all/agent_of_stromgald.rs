// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Stromgald {R}
//! Creature — Human Knight, 1/1
//!
//! {R}: Add {B}.
// End of the generated card header.
// Provisional (unread d2e52f6b32ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfStromgald
    .abilities(&[Ability::mana(
        Cost::mana(mana("{R}")),
        ManaSet::one(ManaColor::Black),
    )])
    .card();
