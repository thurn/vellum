// Generated from the card store by `just card header`: notes go below the end marker.
//! Zagras, Thief of Heartbeats {4}{B}{R}
//! Legendary Creature — Vampire Rogue, 4/4
//!
//! This spell costs {1} less to cast for each creature in your party.
//! Flying, deathtouch, haste
//! Other creatures you control have deathtouch.
//! Whenever a creature you control deals combat damage to a planeswalker, destroy that
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ZagrasThiefOfHeartbeats
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Permanent(&const { Filter::Types(Types::PLANESWALKER) }),
        ))
        .effect(&destroy(that_card())),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Planeswalker))])])
    .card();
