// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent River Spirit {U}{U}
//! Creature — Spirit, 4/5
//!
//! As an additional cost to cast this spell, waterbend {5}. (While paying a waterbend cost, you can
//! tap your artifacts and creatures to help. Each one pays for {1}.)
//! Flying, ward {2} (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays {2}.)
//! When this creature enters, scry 2.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenevolentRiverSpirit
    .additional_cost(&[CostPart::OneOf(&[Cost::of(
        ManaCost::generic(5),
        &[CostPart::waterbend(5)],
    )])])
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&scry(you(), 2)),
    ])
    .card();
