// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirst for Meaning {2}{U}
//! Instant
//!
//! Draw three cards. Then discard two cards unless you discard an enchantment card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirstForMeaning
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        unless(
            &discard(you(), 2),
            you(),
            Cost::part(&CostPart::discard(Filter::Types(Types::ENCHANTMENT))),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
