// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilica Stalker {5}{B}
//! Creature — Vampire Detective, 3/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you gain 1 life and surveil 1. (Look at
//! the top card of your library. You may put it into your graveyard.)
//! Disguise {4}{B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasilicaStalker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[gain_life(you(), 1), surveil(you(), 1)])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{B}")))])
    .card();
