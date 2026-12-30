// Generated from the card store by `just card header`: notes go below the end marker.
//! Mandate of Abaddon {3}{B}
//! Sorcery
//!
//! Choose target creature you control. Destroy all creatures with power less than that creature's
//! power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MandateOfAbaddon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&destroy(permanents(Filter::All(&[
            creature(),
            Filter::stat(
                Stat::Power,
                Comparison::LessThan,
                StatValue::Amount(&Amount::Power(target())),
            ),
        ]))))])
    .card();
