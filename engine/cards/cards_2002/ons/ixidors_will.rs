// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixidor's Will {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2} for each Wizard on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IxidorsWill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Wizard))),
            ))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
