// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Junker {6}{B}
//! Artifact — Vehicle, 4/3
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! When this Vehicle enters, for each player, destroy up to one target creature that player
//! controls. If a creature you controlled was destroyed this way, put two +1/+1 counters on this
//! Vehicle.
//! Crew 2
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicJunker
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        when_enters(&sequence(&[
            destroy(target()),
            if_then(
                Condition::AnyWasControlledBy(Objects::Those, &Players::You),
                &add_counters(this(), CounterKind::PlusOne, 2),
            ),
        ]))
        .target(&TargetSpec::permanent(creature()).for_each_player()),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
