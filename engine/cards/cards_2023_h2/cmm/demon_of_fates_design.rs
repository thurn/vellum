// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon of Fate's Design {4}{B}{B}
//! Enchantment Creature — Demon, 6/6
//!
//! Flying, trample
//! Once during each of your turns, you may cast an enchantment spell by paying life equal to its
//! mana value rather than paying its mana cost.
//! {2}{B}, Sacrifice another enchantment: This creature gets +X/+0 until end of turn, where X is
//! the sacrificed enchantment's mana value.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonOfFatesDesign
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::life_for_mana_value_once(
            Filter::Types(Types::ENCHANTMENT),
            ZoneSet::ALL,
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(
                Types::ENCHANTMENT,
            ))],
        ))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
