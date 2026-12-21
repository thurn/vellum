// Generated from the card store by `just card header`: notes go below the end marker.
//! Horror of the Dim {4}{B}
//! Creature — Horror, 3/4
//!
//! {U}: This creature gains hexproof until end of turn. (It can't be the target of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Phase draft c09fceb069e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
