// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell the Mighty {4}{W}
//! Sorcery
//!
//! Destroy all creatures with power greater than target creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FellTheMighty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(permanents(Filter::All(&[
            creature(),
            Filter::stat(
                Stat::Power,
                Comparison::MoreThan,
                StatValue::Amount(&Amount::Power(target())),
            ),
        ]))))])
    .card();
