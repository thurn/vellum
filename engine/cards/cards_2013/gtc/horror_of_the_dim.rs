// Generated from the card store by `just card header`: notes go below the end marker.
//! Horror of the Dim {4}{B}
//! Creature — Horror, 3/4
//!
//! {U}: This creature gains hexproof until end of turn. (It can't be the target of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Provisional (unread c09fceb069e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorrorOfTheDim
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
