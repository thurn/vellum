// Generated from the card store by `just card header`: notes go below the end marker.
//! Time to Feed {2}{G}
//! Sorcery
//!
//! Choose target creature an opponent controls. When that creature dies this turn, you gain 3 life.
//! Target creature you control fights that creature. (Each deals damage equal to its power to the
//! other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TimeToFeed
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                TargetSpec::permanent(creature_you_control()),
            ])
            .effect(&sequence(&[
                delay_with(1, target()),
                fight(nth_target(1), target()),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::Carried(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&gain_life(you(), 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
