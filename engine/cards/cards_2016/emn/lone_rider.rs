// Generated from the card store by `just card header`: notes go below the end marker.
//! Lone Rider {1}{W}
//! Creature — Human Knight, 1/1
//!
//! First strike, lifelink
//! At the beginning of the end step, if you gained 3 or more life this turn, transform this
//! creature.
//!
//! It That Rides as One
//! Creature — Eldrazi Horror, 4/4
//!
//! First strike, trample, lifelink
// End of the generated card header.
// Provisional (unread 9c6e09e4a995, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LoneRider,
    PrintedShape::LoneRider,
    &[
        Printed::LoneRider
            .keywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ))
                    .effect(&transform(this())),
            ]),
        Printed::ItThatRidesAsOne.keywords(
            Keywords::FIRST_STRIKE
                .union(Keywords::LIFELINK)
                .union(Keywords::TRAMPLE),
        ),
    ],
);
