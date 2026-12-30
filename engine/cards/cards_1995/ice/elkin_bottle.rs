// Generated from the card store by `just card header`: notes go below the end marker.
//! Elkin Bottle {3}
//! Artifact
//!
//! {3}, {T}: Exile the top card of your library. Until the beginning of your next upkeep, you may
//! play that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElkinBottle
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextUpkeep,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
