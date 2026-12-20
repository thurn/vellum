// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Wolf {1}{G}
//! Creature — Wolf, 2/2
//!
//! {2}{G}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 046b552946e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentWolf
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
