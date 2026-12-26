// Generated from the card store by `just card header`: notes go below the end marker.
//! Rethink {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}, where X is its mana value.
// End of the generated card header.
// Provisional (unread 033e3c276725, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rethink
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::ManaValue(target()))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
