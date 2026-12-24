// Generated from the card store by `just card header`: notes go below the end marker.
//! Whip Sergeant {2}{R}
//! Creature — Human Soldier, 2/1
//!
//! {R}: Target creature gains haste until end of turn. (It can attack this turn.)
// End of the generated card header.
// Provisional (unread 4aa8ccc3f4a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhipSergeant
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
