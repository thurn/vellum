// Generated from the card store by `just card header`: notes go below the end marker.
//! Hit the Mother Lode {4}{R}{R}{R}
//! Sorcery
//!
//! Discover 10. If the discovered card's mana value is less than 10, create a number of tapped
//! Treasure tokens equal to the difference. (To discover 10, exile cards from the top of your
//! library until you exile a nonland card with mana value 10 or less. Cast it without paying its
//! mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;

/// 10 less the discovered card's mana value, which is never more than 10.
const DIFFERENCE: Amount = Amount::Difference(&Amount::Fixed(10), &Amount::ThatMany);

static TREASURES: Effect = create_tokens_arriving(you(), &TREASURE, DIFFERENCE, Arrival::TAPPED);

pub static CARD: CardDef = Printed::HitTheMotherLode
    .abilities(&[Ability::spell().effect(&discover_then(Amount::Fixed(10), &TREASURES))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
