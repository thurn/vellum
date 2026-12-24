// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of the Old Ways {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! {R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 6530d15b9e03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfTheOldWays
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
