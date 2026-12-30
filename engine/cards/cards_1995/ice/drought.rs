// Generated from the card store by `just card header`: notes go below the end marker.
//! Drought {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
//! Spells cost an additional "Sacrifice a Swamp" to cast for each black mana symbol in their mana
//! costs.
//! Activated abilities cost an additional "Sacrifice a Swamp" to activate for each black mana
//! symbol in their activation costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Sacrifice a Swamp."
const SWAMP: CostPart = CostPart::sacrifice(Filter::Subtype(Subtype::Swamp));

pub static CARD: CardDef =
    Printed::Drought
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{W}{W}"))),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::EachPlayer,
                Filter::Any,
                SpellCost::PartPerSymbol(&SWAMP, ManaColor::Black),
            )),
            Ability::rule_change(&RuleChange::ability_costs_also(
                AbilityCost::of(AbilitySources::Any).for_each_symbol(ManaColor::Black),
                &SWAMP,
            )),
        ])
        .card();
