// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandals of Abdallah {4}
//! Artifact
//!
//! {2}, {T}: Target creature gains islandwalk until end of turn. When that creature dies this turn,
//! destroy this artifact. (A creature with islandwalk can't be blocked as long as defending player
//! controls an Island.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandalsOfAbdallah
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::ISLANDWALK)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&destroy(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
