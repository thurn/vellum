// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Return {4}{B}{B}{B}
//! Instant
//!
//! Put target creature card from a graveyard onto the battlefield under your control. It gains
//! indestructible. If it's your turn, scry 2.
// End of the generated card header.
// Phase draft 083a4064a0f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::FatedReturn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
            }),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::Indefinite,
            ),
            if_then(Condition::TurnOf(Players::You), &scry(you(), 2)),
        ]))])
    .card();
