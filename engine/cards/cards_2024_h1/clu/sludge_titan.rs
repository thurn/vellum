// Generated from the card store by `just card header`: notes go below the end marker.
//! Sludge Titan {4}{B/G}{B/G}
//! Creature — Zombie Giant, 6/6
//!
//! Trample
//! Whenever this creature enters or attacks, mill five cards. You may put a creature card and/or a
//! land card from among them into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MILL_AND_TAKE: Effect = sequence(&[
    mill(you(), 5),
    sequence(&[
        choose_one_of_each(
            you(),
            Objects::Matching(
                &those(),
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            ),
            Prompt::new(Purpose::Look).places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]),
]);

pub static CARD: CardDef = Printed::SludgeTitan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&MILL_AND_TAKE),
        whenever_attacks(&MILL_AND_TAKE).in_paragraph_before(),
    ])
    .card();
