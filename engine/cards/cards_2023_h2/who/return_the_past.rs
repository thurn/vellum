// Generated from the card store by `just card header`: notes go below the end marker.
//! Return the Past {4}{R}{R}
//! Enchantment
//!
//! During your turn, each instant and sorcery card in your graveyard has flashback. Its flashback
//! cost is equal to its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FLASHBACK_ON_YOUR_TURN: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        instant_or_sorcery(),
        yours(),
        Filter::InZone(Zone::Graveyard),
    ])),
    condition: Some(Condition::TurnOf(Players::You)),
    modifications: &[Modification::GrantFlashback {
        cost: FlashbackCost::ItsManaCost,
    }],
};

pub static CARD: CardDef = Printed::ReturnThePast
    .abilities(&[Ability::static_ability(&FLASHBACK_ON_YOUR_TURN)])
    .card();
