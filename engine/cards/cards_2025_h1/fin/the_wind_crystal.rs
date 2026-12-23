// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wind Crystal {2}{W}{W}
//! Legendary Artifact
//!
//! White spells you cast cost {1} less to cast.
//! If you would gain life, you gain twice that much life instead.
//! {4}{W}{W}, {T}: Creatures you control gain flying and lifelink until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWindCrystal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::WHITE),
            SpellCost::Less(1),
        )),
        Ability::replacing(&Replacement::multiplies_life_gained(Players::You, 2)),
        Ability::activated(Cost::of(mana("{4}{W}{W}"), &[CostPart::TAP])).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
