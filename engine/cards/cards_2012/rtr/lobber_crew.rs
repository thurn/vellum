// Generated from the card store by `just card header`: notes go below the end marker.
//! Lobber Crew {2}{R}
//! Creature — Goblin Warrior, 0/4
//!
//! Defender
//! {T}: This creature deals 1 damage to each opponent.
//! Whenever you cast a multicolored spell, untap this creature.
// End of the generated card header.
// Provisional (unread c158bc1bda79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LobberCrew
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&Effect::Untap(this())),
    ])
    .card();
