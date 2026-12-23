// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: G.F. Cerberus {2}{R}{R}
//! Enchantment Creature — Saga Dog, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
//! II — Double — When you next cast an instant or sorcery spell this turn, copy it. You may choose
//! new targets for the copy.
//! III — Triple — When you next cast an instant or sorcery spell this turn, copy it twice. You may
//! choose new targets for the copies.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery spell."
const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::SummonGFCerberus
    .abilities(&[
        Ability::chapter(1).effect(&surveil(you(), 1)),
        Ability::chapter(2).effect(&delay(3)),
        Ability::chapter(3).effect(&delay(4)),
        Ability::triggered(&Trigger::casts(Players::You, INSTANT_OR_SORCERY).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::triggered(&Trigger::casts(Players::You, INSTANT_OR_SORCERY).next_this_turn())
            .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Double"), FlavorWord::new(2, "Triple")])
    .card();
