// Generated from the card store by `just card header`: notes go below the end marker.
//! Storied Veteran {B}
//! Creature — Klingon Advisor, 2/1
//!
//! This creature can't block.
//! You may cast this card from your graveyard. If you do, it enters with a finality counter on it.
//! (If a creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoriedVeteran
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[],
        enters_with: Some(CounterKind::Finality),
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::StoriedVeteran;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("cast from the graveyard, it enters with a finality counter")
                .graveyard(P0, &[SELF])
                .battlefield(P0, &[Card::Swamp])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: SELF,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    Resolve,
                    ME.controls(SELF, 1),
                    ME.counters(SELF, CounterKind::Finality, 1),
                ]),
        ];
}
