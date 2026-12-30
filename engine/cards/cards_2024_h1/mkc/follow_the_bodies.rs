// Generated from the card store by `just card header`: notes go below the end marker.
//! Follow the Bodies {2}{U}
//! Sorcery
//!
//! Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard from the
//! battlefield this turn.)
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::FollowTheBodies
    .abilities(&[
        Ability::gravestorm(),
        Ability::spell().effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
