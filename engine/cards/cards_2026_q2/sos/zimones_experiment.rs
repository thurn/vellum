// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone's Experiment {3}{G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal up to two creature and/or land cards
//! from among them, then put the rest on the bottom of your library in a random order. Put all land
//! cards revealed this way onto the battlefield tapped and put all creature cards revealed this way
//! into your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZimonesExperiment
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        5,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            to: PutTo::LandsTappedElseHand,
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
