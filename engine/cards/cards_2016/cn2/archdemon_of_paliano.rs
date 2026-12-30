// Generated from the card store by `just card header`: notes go below the end marker.
//! Archdemon of Paliano {2}{B}{B}
//! Creature — Demon, 5/4
//!
//! Draft this card face up.
//! As long as this card is face up during the draft, you can't look at booster packs and must draft
//! cards at random. After you draft three cards this way, turn this card face down. (You may look
//! at cards as you draft them.)
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchdemonOfPaliano
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::DraftAtRandom),
    ])
    .wordings(&[Wording::of(1).before_keywords()])
    .card();
