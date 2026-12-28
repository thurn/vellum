// Generated from the card store by `just card header`: notes go below the end marker.
//! Okiba-Gang Shinobi {3}{B}{B}
//! Creature — Rat Ninja, 3/2
//!
//! Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, that player discards two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkibaGangShinobi
    .abilities(&[
        Ability::ninjutsu(mana("{3}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
