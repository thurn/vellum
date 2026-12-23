// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire's Kiss {1}{B}
//! Sorcery
//!
//! Target player loses 2 life and you gain 2 life. Create two Blood tokens. (They're artifacts with
//! "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Phase draft 7ed621a77d9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::VampiresKiss
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
            create_tokens(you(), &BLOOD, 2),
        ]))])
    .card()
    .creating(&[&BLOOD]);
