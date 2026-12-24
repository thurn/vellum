// Generated from the card store by `just card header`: notes go below the end marker.
//! Arwen's Gift {3}{U}
//! Sorcery
//!
//! This spell costs {1} less to cast if you control two or more legendary creatures.
//! Scry 2, then draw two cards.
// End of the generated card header.
// Provisional (unread 795b4d44facc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArwensGift
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::spell()
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[scry(you(), 2), draw(you(), 2)])),
    ])
    .card();
