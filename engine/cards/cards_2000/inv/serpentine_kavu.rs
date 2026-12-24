// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpentine Kavu {4}{G}
//! Creature — Kavu, 4/4
//!
//! {R}: This creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 9408235286e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentineKavu
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
