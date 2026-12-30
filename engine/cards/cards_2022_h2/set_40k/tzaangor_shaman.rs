// Generated from the card store by `just card header`: notes go below the end marker.
//! Tzaangor Shaman {2}{U}{R}
//! Creature — Mutant Shaman, 3/3
//!
//! Flying
//! Sorcerous Elixir — Whenever this creature deals combat damage to a player, copy the next instant
//! or sorcery spell you cast this turn when you cast it. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TzaangorShaman
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&delay(1)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Sorcerous Elixir")])
    .card();
