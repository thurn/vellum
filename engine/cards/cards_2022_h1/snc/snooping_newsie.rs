// Generated from the card store by `just card header`: notes go below the end marker.
//! Snooping Newsie {U}{B}
//! Creature — Human Rogue, 2/2
//!
//! When this creature enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
//! As long as there are five or more mana values among cards in your graveyard, this creature gets
//! +1/+1 and has lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as there are five or more mana values among cards in your graveyard".
const FIVE_MANA_VALUES: Condition = Condition::Compare(
    Amount::Distinct(Quality::ManaValue, &graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::SnoopingNewsie
    .abilities(&[
        when_enters(&mill(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(FIVE_MANA_VALUES),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
    ])
    .card();
