// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Palliator {2}{W}
//! Creature — Fox Cleric, 0/2
//!
//! {T}: Prevent the next 1 damage that would be dealt to each creature and each player this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsunePalliator
    .abilities(&[Ability::activated(Cost::TAP).effect(&prevent_next_damage(
        Recipients::Both(Players::EachPlayer, permanents(creature())),
        1,
    ))])
    .card();
