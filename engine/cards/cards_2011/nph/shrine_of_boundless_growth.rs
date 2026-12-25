// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine of Boundless Growth {3}
//! Artifact
//!
//! At the beginning of your upkeep and whenever you cast a green spell, put a charge counter on
//! this artifact.
//! {T}, Sacrifice this artifact: Add {C} for each charge counter on this artifact.
// End of the generated card header.
// Provisional (unread da5a645c698f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::casts(Players::You, Filter::Colors(Colors::GREEN));
const EVENT_TRIGGER_1: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::You).also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::ShrineOfBoundlessGrowth
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Counters(Objects::This, CounterKind::Charge),
            )],
        ),
    ])
    .card();
