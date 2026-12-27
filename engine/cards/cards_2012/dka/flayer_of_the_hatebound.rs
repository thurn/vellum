// Generated from the card store by `just card header`: notes go below the end marker.
//! Flayer of the Hatebound {5}{R}
//! Creature — Devil, 4/2
//!
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
//! Whenever this creature or another creature enters from your graveyard, that creature deals
//! damage equal to its power to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "This creature or another creature enters from your graveyard": only your own cards are in
/// your graveyard.
const FROM_YOUR_GRAVEYARD: Trigger = Trigger::of(
    TriggerEvent::EntersFrom(Zone::Graveyard),
    Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Owned(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FlayerOfTheHatebound
    .abilities(&[
        Ability::undying(),
        Ability::triggered(&FROM_YOUR_GRAVEYARD)
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                Objects::TriggeredOn,
                &Recipients::target(vellum_card::SpecIx::new(0)),
                Amount::Power(Objects::TriggeredOn),
            )),
    ])
    .card();
