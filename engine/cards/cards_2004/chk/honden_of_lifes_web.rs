// Generated from the card store by `just card header`: notes go below the end marker.
//! Honden of Life's Web {4}{G}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, create a 1/1 colorless Spirit creature token for each Shrine
//! you control.
// End of the generated card header.
// Phase draft 11baba4311dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Honden of Life's Web
static SPIRIT: CardDef = Token::SpiritToken.card();

pub static CARD: CardDef = Printed::HondenOfLifesWeb
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &SPIRIT,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Shrine),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&SPIRIT]);
