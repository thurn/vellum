// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Devotee {1}{B}
//! Creature — Dog Cleric, 2/1
//!
//! {1}: Add {W}, {B}, or {G}. Activate only once each turn.
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanDevotee
    .abilities(&[
        Ability::mana(
            Cost::mana(mana("{1}")),
            ManaSet {
                colors: 0b01_0101,
                amount: 1,
            },
        )
        .once_each_turn(),
        Ability::activated(Cost::mana(mana("{2}{B}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
