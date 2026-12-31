// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorching Lava {1}{R}
//! Instant
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Scorching Lava deals 2 damage to any target. If this spell was kicked, that creature can't be
//! regenerated this turn and if it would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchingLava
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            if_then(
                Condition::All(&[
                    Condition::Paid(CastingKind::Kicker),
                    Condition::Is(target(), creature()),
                ]),
                &sequence(&[
                    change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Regenerate(target()),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                    exile_instead_if_dies_this_turn(target()),
                ]),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
