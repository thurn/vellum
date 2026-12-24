// Generated from the card store by `just card header`: notes go below the end marker.
//! Baku Altar {2}
//! Artifact
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this artifact.
//! {2}, {T}, Remove a ki counter from this artifact: Create a 1/1 colorless Spirit creature token.
// End of the generated card header.
// Phase draft 310d6adfbca3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Baku Altar
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::BakuAltar
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1))),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Ki)],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
