// Generated from the card store by `just card header`: notes go below the end marker.
//! Conjurer's Bauble {1}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Put up to one target card from your graveyard on the bottom of
//! your library. Draw a card.
// End of the generated card header.
// Provisional (unread 2151b06528db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConjurersBauble
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Bottom),
            draw(you(), 1),
        ]))])
    .card();
