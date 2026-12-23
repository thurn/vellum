// Generated from the card store by `just card header`: notes go below the end marker.
//! Sophic Centaur {3}{G}
//! Creature — Centaur Spellshaper, 1/1
//!
//! {2}{G}{G}, {T}, Discard a card: You gain 2 life for each card in your hand.
// End of the generated card header.
// Phase draft a92646b91c18: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SophicCentaur
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        ),
    })])
    .card();
