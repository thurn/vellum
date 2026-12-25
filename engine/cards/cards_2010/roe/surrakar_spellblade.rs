// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrakar Spellblade {1}{U}{U}
//! Creature — Surrakar, 2/1
//!
//! Whenever you cast an instant or sorcery spell, you may put a charge counter on this creature.
//! Whenever this creature deals combat damage to a player, you may draw X cards, where X is the
//! number of charge counters on it.
// End of the generated card header.
// Provisional (unread 77e40ac22dfa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurrakarSpellblade
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&may(you(), &add_counters(this(), CounterKind::Charge, 1))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .effect(&may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Counters(Objects::This, CounterKind::Charge),
                },
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
