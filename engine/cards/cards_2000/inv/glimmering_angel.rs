// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmering Angel {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread 5910b295dc4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimmeringAngel
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
