// Generated from the card store by `just card header`: notes go below the end marker.
//! Dalek Squadron {2}{B}
//! Artifact Creature — Dalek, 3/3
//!
//! Menace
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DalekSquadron
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::myriad()])
    .card();
