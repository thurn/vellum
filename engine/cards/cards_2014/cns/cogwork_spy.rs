// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Spy {3}
//! Artifact Creature — Bird Construct, 2/1
//!
//! Reveal this card as you draft it. You may look at the next card drafted from this booster pack.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CogworkSpy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::drafting(&Drafting::RevealAndLookAtNext)])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();
