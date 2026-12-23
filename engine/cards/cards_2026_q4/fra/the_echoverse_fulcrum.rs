// Generated from the card store by `just card header`: notes go below the end marker.
//! The Echoverse Fulcrum {2}
//! Legendary Artifact
//!
//! When The Echoverse Fulcrum enters, draw a card, then discard a card.
//! {5}, {T}, Exile The Echoverse Fulcrum: Destroy all creatures. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 57dbf453c79a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEchoverseFulcrum
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(
            mana("{5}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
    ])
    .card();
