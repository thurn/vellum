// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for the Necropolis {B}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, put a quest counter on this enchantment.
//! {5}{B}, Sacrifice this enchantment: Put target creature card from a graveyard onto the
//! battlefield under your control. This ability costs {1} less to activate for each quest counter
//! on this enchantment. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::QuestForTheNecropolis
    .abilities(&[
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .effect(&add_counters(this(), CounterKind::Quest, 1)),
        Ability::activated(Cost::of(mana("{5}{B}"), &[CostPart::SACRIFICE]))
            .costs_less_by(&Amount::Counters(Objects::This, CounterKind::Quest))
            .as_a_sorcery()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, creature()))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
