// Generated from the card store by `just card header`: notes go below the end marker.
//! Cobbled Lancer {U}
//! Creature — Zombie Horse, 3/3
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! {3}{U}, Exile this card from your graveyard: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CobbledLancer
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{U}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
