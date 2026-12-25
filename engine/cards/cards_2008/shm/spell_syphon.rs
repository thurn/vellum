// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Syphon {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1} for each blue permanent you control.
// End of the generated card header.
// Provisional (unread 1810f68ba787, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellSyphon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Count(&permanents(
                Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::BLUE)]),
            )))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
