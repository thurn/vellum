// Generated from the card store by `just card header`: notes go below the end marker.
//! Norn's Choirmaster {3}{W}{W}
//! Creature — Phyrexian Angel, 5/4
//!
//! Flying, first strike
//! Whenever a commander you control enters or attacks, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const COMMANDER_YOU_CONTROL: Filter = Filter::All(&[Filter::Commander, yours()]);
const ENTERS_OR_ATTACKS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::A(COMMANDER_YOU_CONTROL)).also(&Trigger::of(
        TriggerEvent::Attacks,
        Subject::A(COMMANDER_YOU_CONTROL),
    ));

pub static CARD: CardDef = Printed::NornsChoirmaster
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).effect(&Effect::Proliferate)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
