// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Cube {5}
//! Artifact
//!
//! Ward {2}
//! Whenever you attack, look at the top six cards of your library. You may cast a spell from among
//! them with mana value less than or equal to the greatest power among attacking creatures you
//! control without paying its mana cost. Put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// One more than the greatest power among your attacking creatures, so that a spell of exactly
/// that mana value can be cast.
const LIMIT: Amount = Amount::Plus(
    1,
    &Amount::Greatest(
        Stat::Power,
        &permanents(Filter::All(&[creature(), Filter::Attacking, yours()])),
    ),
);

pub static CARD: CardDef = Printed::CosmicCube
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&dig_may_cast_free_below(
            you(),
            Amount::Fixed(6),
            &LIMIT,
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();
