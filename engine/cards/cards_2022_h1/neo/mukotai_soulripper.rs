// Generated from the card store by `just card header`: notes go below the end marker.
//! Mukotai Soulripper {1}{B}
//! Artifact — Vehicle, 4/3
//!
//! Whenever this Vehicle attacks, you may sacrifice another artifact or creature. If you do, put a
//! +1/+1 counter on this Vehicle and it gains menace until end of turn.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MukotaiSoulripper
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::ARTIFACT.union(Types::CREATURE))),
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::MENACE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ])),
        Ability::crew(2),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
