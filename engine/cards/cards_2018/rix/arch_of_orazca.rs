// Generated from the card store by `just card header`: notes go below the end marker.
//! Arch of Orazca
//! Land
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! {T}: Add {C}.
//! {5}, {T}: Draw a card. Activate only if you have the city's blessing.
// End of the generated card header.
// Provisional (unread 536292b09e24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchOfOrazca
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
