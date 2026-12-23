// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Train {3}{B}
//! Artifact — Vehicle, 4/4
//!
//! Trample
//! Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle. It becomes a Spirit
//! artifact creature in addition to its other types until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomTrain
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        )]))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddSubtype(Subtype::Spirit),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
