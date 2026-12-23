// Generated from the card store by `just card header`: notes go below the end marker.
//! Geyser Leaper {4}{U}
//! Creature — Human Warrior Ally, 4/3
//!
//! Flying
//! Waterbend {4}: Draw a card, then discard a card. (While paying a waterbend cost, you can tap
//! your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeyserLeaper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::generic(4), &[CostPart::waterbend(4)]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
