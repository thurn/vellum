// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill Pledgemage {1}{W/B}{W/B}
//! Creature — Vampire Cleric, 3/1
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gains your
//! choice of flying or lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 43993999b1ed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverquillPledgemage
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&modify_by_choice(
        this(),
        &[
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
