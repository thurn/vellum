// Generated from the card store by `just card header`: notes go below the end marker.
//! Debtors' Knell {4}{W/B}{W/B}{W/B}
//! Enchantment
//!
//! ({W/B} can be paid with either {W} or {B}.)
//! At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield
//! under your control.
// End of the generated card header.
// Phase draft 17f644b2b53e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::DebtorsKnell
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
            })),
    ])
    .card();
