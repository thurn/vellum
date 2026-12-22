// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Life {1}{B}{B}
//! Sorcery
//!
//! Target player loses 2 life and you gain 2 life.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Phase draft 8dcff695feb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyphonLife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .casting(&[CastingOption::Retrace])
    .card();
