// Generated from the card store by `just card header`: notes go below the end marker.
//! Vat of Rebirth {B}
//! Artifact
//!
//! Whenever another artifact or creature you control is put into a graveyard from the battlefield,
//! put an oil counter on this artifact.
//! {2}{B}, {T}, Remove four oil counters from this artifact: Return target creature card from your
//! graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 5966456f33d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::VatOfRebirth
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Oil, 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::TAP, CostPart::remove_n(CounterKind::Oil, 4)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .card();
