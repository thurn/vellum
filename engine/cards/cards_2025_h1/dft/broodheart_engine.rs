// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodheart Engine {B}{G}
//! Artifact
//!
//! At the beginning of your upkeep, surveil 1.
//! {2}{B}{G}, {T}, Sacrifice this artifact: Return target creature or Vehicle card from your
//! graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroodheartEngine
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
            yours(),
        ])))
        .effect(&return_to_battlefield(target())),
    ])
    .card();
