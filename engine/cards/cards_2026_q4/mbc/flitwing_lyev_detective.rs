// Generated from the card store by `just card header`: notes go below the end marker.
//! Flitwing, Lyev Detective {2}{U}
//! Legendary Creature — Faerie Detective, 1/1
//!
//! Flying
//! If you would create one or more tokens, you may create that many Clue tokens instead. (They're
//! artifacts with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::AddedToken;

pub static CARD: CardDef = Printed::FlitwingLyevDetective
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::may_create_instead(&[
        AddedToken(&crate::tokens::CLUE),
    ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
