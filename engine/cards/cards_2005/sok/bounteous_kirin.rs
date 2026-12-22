// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounteous Kirin {5}{G}{G}
//! Legendary Creature — Kirin Spirit, 4/4
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may gain life equal to that spell's mana value.
// End of the generated card header.
// Phase draft 7c643ed7010e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BounteousKirin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&may(
        you(),
        &Effect::GainLife {
            player: you(),
            amount: Amount::ManaValue(Objects::TriggeredOn),
        },
    ))])
    .card();
