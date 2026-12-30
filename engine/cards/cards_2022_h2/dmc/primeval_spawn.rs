// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Spawn {5}{W}{U}{B}{R}{G}
//! Creature — Avatar, 10/10
//!
//! If this creature would enter and it wasn't cast or no mana was spent to cast it, exile it
//! instead.
//! Vigilance, trample, lifelink
//! When this creature leaves the battlefield, exile the top ten cards of your library. You may cast
//! any number of spells with total mana value 10 or less from among them without paying their mana
//! costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalSpawn
    .keywords(
        Keywords::LIFELINK
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::replacing(&Replacement::this_instead_if_unpaid(Zone::Exile)),
        Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
            exile(top_of_library(&Players::You, 10)),
            may_cast_up_to_total(you(), those(), &CastTerms::FREE, CastBudget::ANY_NUMBER, 10),
        ])),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
