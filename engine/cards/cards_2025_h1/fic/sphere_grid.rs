// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere Grid {1}{G}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that
//! creature.
//! Unlock Ability — Creatures you control with +1/+1 counters on them have reach and trample.
// End of the generated card header.
// Provisional (unread 7d8926db1095, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SphereGrid
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::REACH.union(Keywords::TRAMPLE),
            )],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::new(1, "Unlock Ability")])
    .card();
