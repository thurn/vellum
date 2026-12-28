// Generated from the card store by `just card header`: notes go below the end marker.
//! Amanda Grayson, Logic's Link {3}{G}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Affinity for Vulcans (This spell costs {1} less to cast for each Vulcan you control.)
//! Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VULCANS: Filter = Filter::All(&[Filter::Subtype(Subtype::Vulcan), yours()]);

pub static CARD: CardDef = Printed::AmandaGraysonLogicsLink
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(VULCANS),
        ))),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
