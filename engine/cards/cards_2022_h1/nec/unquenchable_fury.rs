// Generated from the card store by `just card header`: notes go below the end marker.
//! Unquenchable Fury {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature attacks, it deals X damage to defending player,
//! where X is the number of cards in their hand."
//! When this Aura is put into your graveyard from the battlefield, return it to your hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnquenchableFury
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
        )
        .effect(&return_to_hand(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
