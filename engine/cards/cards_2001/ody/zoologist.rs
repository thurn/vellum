// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoologist {3}{G}
//! Creature — Human Druid, 1/2
//!
//! {3}{G}, {T}: Reveal the top card of your library. If it's a creature card, put it onto the
//! battlefield. Otherwise, put it into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Zoologist
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::Is(those(), creature()),
                &put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
                &put_into_graveyard(those()),
            ),
        ])),
    ])
    .card();
