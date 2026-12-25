// Generated from the card store by `just card header`: notes go below the end marker.
//! Buried Treasure {2}
//! Artifact — Treasure
//!
//! {T}, Sacrifice this artifact: Add one mana of any color.
//! {5}, Exile this card from your graveyard: Discover 5. Activate only as a sorcery. (Exile cards
//! from the top of your library until you exile a nonland card with mana value 5 or less. Cast it
//! without paying its mana cost or put it into your hand. Put the rest on the bottom in a random
//! order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(5));

pub static CARD: CardDef = Printed::BuriedTreasure
    .abilities(&[
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&DISCOVER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
