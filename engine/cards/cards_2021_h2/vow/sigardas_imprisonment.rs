// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda's Imprisonment {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {4}{W}: Exile enchanted creature. Create a Blood token. (It's an artifact with "{1}, {T},
//! Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 2b1c6dbb11c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::SigardasImprisonment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&sequence(&[
            exile(Objects::AttachedTo),
            create_tokens(you(), &BLOOD, 1),
        ])),
    ])
    .card()
    .creating(&[&BLOOD]);
