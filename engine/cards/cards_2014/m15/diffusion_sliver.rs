// Generated from the card store by `just card header`: notes go below the end marker.
//! Diffusion Sliver {1}{U}
//! Creature — Sliver, 1/1
//!
//! Whenever a Sliver creature you control becomes the target of a spell or ability an opponent
//! controls, counter that spell or ability unless its controller pays {2}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        Filter::Subtype(Subtype::Sliver),
        yours(),
    ])),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::DiffusionSliver
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&unless(
        &counter(Objects::TriggeredOn),
        controller_of(Objects::TriggeredOn),
        Cost::mana(mana("{2}")),
    ))])
    .card();
