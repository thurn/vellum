// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgothian Sylex {4}
//! Artifact
//!
//! {1}, {T}: Each nontoken permanent with a name originally printed in the Antiquities expansion is
//! sacrificed by its controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgothianSylex
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sacrifice(permanents(
            Filter::All(&[
                Filter::Not(&Filter::Token),
                Filter::NameFirstPrintedIn(FirstPrinted::Atq),
            ]),
        ))),
    ])
    .card();
