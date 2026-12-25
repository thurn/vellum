// Generated from the card store by `just card header`: notes go below the end marker.
//! Override {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1} for each artifact you control.
// End of the generated card header.
// Provisional (unread ee2801208a0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CardOverride
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Count(&permanents(
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            )))),
        ))])
    .card();
