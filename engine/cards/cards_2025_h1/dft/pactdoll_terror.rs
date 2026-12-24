// Generated from the card store by `just card header`: notes go below the end marker.
//! Pactdoll Terror {3}{B}
//! Artifact Creature — Toy, 3/4
//!
//! Whenever this creature or another artifact you control enters, each opponent loses 1 life and
//! you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PactdollTerror
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::ThisOr(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()])),
    ))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
