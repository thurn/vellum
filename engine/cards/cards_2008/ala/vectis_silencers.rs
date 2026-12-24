// Generated from the card store by `just card header`: notes go below the end marker.
//! Vectis Silencers {2}{U}
//! Artifact Creature — Human Rogue, 1/2
//!
//! {2}{B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy that creature.)
// End of the generated card header.
// Provisional (unread 28897ac6f08a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VectisSilencers
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
