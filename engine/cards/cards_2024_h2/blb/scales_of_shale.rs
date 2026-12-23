// Generated from the card store by `just card header`: notes go below the end marker.
//! Scales of Shale {2}{B}
//! Instant
//!
//! Affinity for Lizards (This spell costs {1} less to cast for each Lizard you control.)
//! Target creature gets +2/+0 and gains lifelink and indestructible until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScalesOfShale
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[Filter::Subtype(Subtype::Lizard), yours()])),
        ))),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
