// Generated from the card store by `just card header`: notes go below the end marker.
//! Perfect Intimidation {3}{B}
//! Sorcery
//!
//! Choose one or both —
//! • Target opponent exiles two cards from their hand.
//! • Remove all counters from target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::PerfectIntimidation
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &sequence(&[
                    Effect::ChooseCards {
                        player: target_player(),
                        among: cards_in(Zone::Hand, &target_player(), Filter::Any),
                        count: Amount::Fixed(2),
                        limit: PickLimit::Exactly,
                        prompt: Prompt::new(Purpose::Choose),
                    },
                    exile(those()),
                ]),
                &[TargetSpec::opponent()],
            ),
            Mode::new(&remove_all_counters(target()), &[TargetSpec::creature()]),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
