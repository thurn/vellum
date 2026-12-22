// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Image {4}{G/U}{G/U}
//! Sorcery
//!
//! Create a token that's a copy of target creature.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Phase draft 387e86844435: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingImage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Retrace])
    .card();
