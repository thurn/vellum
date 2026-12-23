// Generated from the card store by `just card header`: notes go below the end marker.
//! Memnarch, the Warden {10}
//! Legendary Artifact Creature — Wizard, 8/9
//!
//! Indestructible
//! When Memnarch enters, create two 1/1 colorless Myr artifact creature tokens.
//! Whenever Memnarch attacks, draw a card for each artifact you control.
// End of the generated card header.
// Phase draft c7f68d33399e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Memnarch, the Warden
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::MemnarchTheWarden
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        when_enters(&create_tokens(you(), &MYR, 2)),
        whenever_attacks(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        }),
    ])
    .card()
    .creating(&[&MYR]);
