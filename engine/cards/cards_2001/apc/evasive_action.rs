// Generated from the card store by `just card header`: notes go below the end marker.
//! Evasive Action {1}{U}
//! Instant
//!
//! Domain — Counter target spell unless its controller pays {1} for each basic land type among
//! lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvasiveAction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
