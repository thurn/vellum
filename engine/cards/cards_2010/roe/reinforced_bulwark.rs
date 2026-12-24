// Generated from the card store by `just card header`: notes go below the end marker.
//! Reinforced Bulwark {3}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {T}: Prevent the next 1 damage that would be dealt to you this turn.
// End of the generated card header.
// Provisional (unread 9effe911fb67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReinforcedBulwark
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&prevent_next_damage(Recipients::Players(you()), 1))
    ])
    .card();
