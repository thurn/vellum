// Generated from the card store by `just card header`: notes go below the end marker.
//! Yue, the Moon Spirit {3}{U}
//! Legendary Creature — Spirit Ally, 3/3
//!
//! Flying, vigilance
//! Waterbend {5}, {T}: You may cast a noncreature spell from your hand without paying its mana
//! cost. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one
//! pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YueTheMoonSpirit
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(5),
        &[CostPart::waterbend(5), CostPart::TAP],
    ))
    .effect(&may_cast_on(
        you(),
        cards_in(Zone::Hand, &Players::You, Filter::Any),
        &CastTerms::FREE.spells(&noncreature()),
    ))])
    .card();
