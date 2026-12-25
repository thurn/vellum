// Generated from the card store by `just card header`: notes go below the end marker.
//! Star Whale {6}{U}{U}
//! Creature — Alien Whale, 8/8
//!
//! Flying, vigilance
//! Other creatures you control have ward {2}.
//! Suspend 6—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it
//! with six time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread ac6d2524071c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarWhale
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::suspend(6, mana("{1}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
