// Generated from the card store by `just card header`: notes go below the end marker.
//! Scent of Brine {1}{U}
//! Instant
//!
//! Reveal any number of blue cards in your hand. Counter target spell unless its controller pays
//! {1} for each card revealed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScentOfBrine
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                filter: Filter::Colors(Colors::BLUE),
            }),
            unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::ThatMany)),
            ),
        ]))])
    .card();
