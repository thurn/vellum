// Generated from the card store by `just card header`: notes go below the end marker.
//! Exava, Rakdos Blood Witch {2}{B}{R}
//! Legendary Creature — Human Cleric, 3/3
//!
//! First strike, haste
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
//! Each other creature you control with a +1/+1 counter on it has haste.
// End of the generated card header.
// Phase draft acd70d66735e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExavaRakdosBloodWitch
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[
        Ability::UNLEASH[0],
        Ability::UNLEASH[1],
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .card();
