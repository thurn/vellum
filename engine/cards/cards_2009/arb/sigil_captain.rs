// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil Captain {1}{G}{W}{W}
//! Creature — Rhino Soldier, 3/3
//!
//! Whenever a creature you control enters, if that creature is 1/1, put two +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const CREATURE_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::A(creature_you_control()));
/// "1/1".
const ONE_ONE: Filter = Filter::All(&[
    Filter::stat(
        vellum_card::Stat::Power,
        Comparison::Equal,
        vellum_card::StatValue::Number(1),
    ),
    Filter::stat(
        vellum_card::Stat::Toughness,
        Comparison::Equal,
        vellum_card::StatValue::Number(1),
    ),
]);

pub static CARD: CardDef = Printed::SigilCaptain
    .abilities(&[Ability::triggered(&CREATURE_ENTERS)
        .only_if(&Condition::Is(Objects::TriggeredOn, ONE_ONE))
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 2))])
    .card();
