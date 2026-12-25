// Generated from the card store by `just card header`: notes go below the end marker.
//! Orazca Puzzle-Door {U}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Look at the top two cards of your library. Put one of those
//! cards into your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrazcaPuzzleDoor
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &dig_choose(
                you(),
                2,
                &Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                },
                LibraryRest::Graveyard,
            ),
        ),
    ])
    .card();
