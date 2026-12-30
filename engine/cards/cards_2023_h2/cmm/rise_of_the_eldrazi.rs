// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Eldrazi {9}{C}{C}{C}
//! Sorcery
//!
//! This spell can't be countered.
//! Destroy target permanent. Target player draws four cards. Take an extra turn after this one.
//! Exile Rise of the Eldrazi.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseOfTheEldrazi
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, Filter::Any),
                TargetSpec::player(),
            ])
            .effect(&sequence(&[
                destroy(target()),
                draw(nth_target_player(1), 4),
                extra_turn(you()),
                exile(this()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
