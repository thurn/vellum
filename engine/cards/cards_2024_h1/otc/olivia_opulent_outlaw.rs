// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia, Opulent Outlaw {1}{R}{W}{B}
//! Legendary Creature — Vampire Assassin, 3/3
//!
//! Flying, lifelink
//! Whenever one or more outlaws you control deal combat damage to a player, create a Treasure
//! token. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
//! {3}, Sacrifice two Treasures: Put two +1/+1 counters on each creature you control. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (unread e759054e160e, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Assassin),
            Filter::Subtype(Subtype::Mercenary),
            Filter::Subtype(Subtype::Pirate),
            Filter::Subtype(Subtype::Rogue),
            Filter::Subtype(Subtype::Warlock),
        ]),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::OliviaOpulentOutlaw
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Treasure), 2)],
        ))
        .as_a_sorcery()
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
