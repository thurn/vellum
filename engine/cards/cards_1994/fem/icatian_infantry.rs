// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Infantry {W}
//! Creature — Human Soldier, 1/1
//!
//! {1}: This creature gains first strike until end of turn.
//! {1}: This creature gains banding until end of turn. (Any creatures with banding, and up to one
//! without, can attack in a band. Bands are blocked as a group. If any creatures with banding you
//! control are blocking or being blocked by a creature, you divide that creature's combat damage,
//! not its controller, among any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (unread a65e296088de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianInfantry
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::BANDING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
