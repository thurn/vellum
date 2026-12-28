// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion Stone {3}
//! Artifact
//!
//! {4}, {T}: Put a fate counter on target permanent.
//! {5}, {T}, Sacrifice this artifact: Destroy each nonland permanent without a fate counter on it,
//! then remove all fate counters from all permanents.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EVERY_PERMANENT: Objects = permanents(Filter::Any);

pub static CARD: CardDef = Printed::OblivionStone
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&add_counters(target(), CounterKind::Fate, 1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                destroy(permanents(Filter::All(&[
                    nonland(),
                    Filter::Not(&Filter::WithCounter(Some(CounterKind::Fate))),
                ]))),
                remove_all_counters_of_kind(&EVERY_PERMANENT, CounterKind::Fate),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
