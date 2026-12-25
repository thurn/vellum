// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthquake Dragon {14}{G}
//! Creature — Elemental Dragon, 10/10
//!
//! This spell costs {X} less to cast, where X is the total mana value of Dragons you control.
//! Flying, trample
//! {2}{G}, Sacrifice a land: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d05c3861f51f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthquakeDragon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::ManaValue(permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ])))),
        ))
        .on_the_stack()
        .where_x(),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
