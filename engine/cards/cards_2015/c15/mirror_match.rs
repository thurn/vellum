// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Match {4}{U}{U}
//! Instant
//!
//! Cast this spell only during the declare blockers step.
//! For each creature attacking you or a planeswalker you control, create a token that's a copy of
//! that creature and that's blocking that creature. Exile those tokens at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorMatch
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_copies_blocking(
                you(),
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::AttackingYouOrYourPlaneswalkers,
                    ]),
                },
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&exile(Objects::Carried)),
    ])
    .cast_only_if(&during(None, TurnPoint::Step(TurnStep::DeclareBlockers)))
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
