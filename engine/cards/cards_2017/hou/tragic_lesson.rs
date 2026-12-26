// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Lesson {2}{U}
//! Instant
//!
//! Draw two cards. Then discard a card unless you return a land you control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicLesson
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_then(Condition::Not(&Condition::Did), &discard(you(), 1)),
        ]),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
