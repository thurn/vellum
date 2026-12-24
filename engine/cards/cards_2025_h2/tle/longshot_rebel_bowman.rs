// Generated from the card store by `just card header`: notes go below the end marker.
//! Longshot, Rebel Bowman {3}{R}
//! Legendary Creature — Human Rebel Ally, 3/3
//!
//! Reach (This creature can block creatures with flying.)
//! Noncreature spells you cast cost {1} less to cast.
//! Whenever you cast a noncreature spell, Longshot deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread 31f29642723e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongshotRebelBowman
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
