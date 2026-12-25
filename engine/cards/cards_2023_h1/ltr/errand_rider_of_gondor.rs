// Generated from the card store by `just card header`: notes go below the end marker.
//! Errand-Rider of Gondor {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! When this creature enters, draw a card. Then if you don't control a legendary creature, put a
//! card from your hand on the bottom of your library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::ErrandRiderOfGondor
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        if_then(
            Condition::Not(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                    yours(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            &sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(Zone::Hand, &Players::You, Filter::Any),
                    count: Amount::Fixed(1),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::PutOnBottom),
                },
                put_into_library(those(), LibraryPosition::Bottom),
            ]),
        ),
    ]))])
    .card();
