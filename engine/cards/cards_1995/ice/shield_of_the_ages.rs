// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of the Ages {2}
//! Artifact
//!
//! {2}: Prevent the next 1 damage that would be dealt to you this turn.
// End of the generated card header.
// Provisional (unread 22b373359b77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldOfTheAges
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .effect(&prevent_next_damage(Recipients::Players(you()), 1))])
    .card();
