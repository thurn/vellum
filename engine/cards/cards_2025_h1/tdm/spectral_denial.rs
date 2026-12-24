// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Denial {X}{U}
//! Instant
//!
//! This spell costs {1} less to cast for each creature you control with power 4 or greater.
//! Counter target spell unless its controller pays {X}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralDenial
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[creature(), yours(), power_at_least(4)])),
        )))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_pays(
                &counter(target()),
                its_controller(),
                mana("{X}"),
            )),
    ])
    .card();
