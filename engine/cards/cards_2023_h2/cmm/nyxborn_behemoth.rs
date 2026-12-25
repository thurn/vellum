// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Behemoth {10}{G}{G}
//! Enchantment Creature — Beast, 10/10
//!
//! This spell costs {X} less to cast, where X is the total mana value of noncreature enchantments
//! you control.
//! Trample
//! {1}{G}, Sacrifice another enchantment: This creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 01f2e9d73835, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyxbornBehemoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::ManaValue(permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ])))),
        ))
        .on_the_stack()
        .where_x(),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::sacrifice_another(Filter::Types(
                Types::ENCHANTMENT,
            ))],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
