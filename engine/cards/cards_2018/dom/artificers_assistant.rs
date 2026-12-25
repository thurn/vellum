// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer's Assistant {U}
//! Creature — Bird, 1/1
//!
//! Flying
//! Whenever you cast a historic spell, scry 1. (Artifacts, legendaries, and Sagas are historic. To
//! scry 1, look at the top card of your library, then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 87a0078a5921, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificersAssistant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic)).effect(&scry(you(), 1)),
    ])
    .card();
