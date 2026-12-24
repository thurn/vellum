// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinner of Souls {2}{G}
//! Creature — Spider Spirit, 4/3
//!
//! Reach
//! Whenever another nontoken creature you control dies, you may reveal cards from the top of your
//! library until you reveal a creature card. Put that card into your hand and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SpinnerOfSouls
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Token),
            Filter::Whose(&Players::You),
        ])),
    ))
    .effect(&may(
        you(),
        &reveal_until_then(
            you(),
            creature(),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        ),
    ))])
    .card();
