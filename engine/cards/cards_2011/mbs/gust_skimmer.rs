// Generated from the card store by `just card header`: notes go below the end marker.
//! Gust-Skimmer {2}
//! Artifact Creature — Insect, 2/1
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread b1a80f645463, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GustSkimmer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
