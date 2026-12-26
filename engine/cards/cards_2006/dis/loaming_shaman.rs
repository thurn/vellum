// Generated from the card store by `just card header`: notes go below the end marker.
//! Loaming Shaman {2}{G}
//! Creature — Centaur Shaman, 3/2
//!
//! When this creature enters, target player shuffles any number of target cards from their
//! graveyard into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LoamingShaman
    .abilities(&[when_enters(&Effect::ShuffleInto {
        player: Players::Target(SpecIx::new(0)),
        cards: nth_target(1),
    })
    .targeting(&[
        TargetSpec::player(),
        TargetSpec::up_to(u8::MAX, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
    ])])
    .card();
