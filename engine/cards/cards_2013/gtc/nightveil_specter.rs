// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightveil Specter {U/B}{U/B}{U/B}
//! Creature — Specter, 2/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player exiles the top card of their
//! library.
//! You may play lands and cast spells from among cards exiled with this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightveilSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&exile_linked(top_of_library(&that_player(), 1))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastExiledWithThis {
                flash: false,
                any_mana: false,
                lands: true,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
