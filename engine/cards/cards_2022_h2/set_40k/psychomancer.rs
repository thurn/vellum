// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychomancer {1}{B}
//! Artifact Creature — Necron Wizard, 1/1
//!
//! Flying
//! Harbinger of Despair — Whenever this creature or another nontoken artifact you control is put
//! into a graveyard from the battlefield or is put into exile from the battlefield, target opponent
//! loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Psychomancer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::DiesOrExiled,
        vellum_card::Subject::ThisOr(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Token),
            Filter::Whose(&Players::You),
        ])),
    ))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        lose_life(target_player(), 1),
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Harbinger of Despair")])
    .card();
