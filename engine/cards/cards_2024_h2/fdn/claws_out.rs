// Generated from the card store by `just card header`: notes go below the end marker.
//! Claws Out {3}{W}{W}
//! Instant
//!
//! Affinity for Cats (This spell costs {1} less to cast for each Cat you control.)
//! Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClawsOut
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Cat),
                Filter::Whose(&Players::You),
            ])),
        ))),
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
