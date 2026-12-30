// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Tyranny {U}{B}{R}
//! Enchantment
//!
//! Whenever a player draws a card, that player loses 2 life unless they pay {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianTyranny
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(each_player()) }).effect(&unless_pays(
            &lose_life(that_player(), 2),
            that_player(),
            mana("{2}"),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
