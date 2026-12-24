// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwing Stormbrood {4}{U}
//! Creature — Dragon, 4/3
//!
//! Flash
//! Flying
//! You may cast sorcery spells and Dragon spells as though they had flash.
//!
//! Dynamic Soar {2}{G}
//! Sorcery — Omen
//!
//! Put three +1/+1 counters on target creature you control. (Then shuffle this card into its
//! owner's library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WhirlwingStormbrood,
    PrintedShape::WhirlwingStormbrood,
    &[
        Printed::WhirlwingStormbrood
            .keywords(Keywords::FLASH.union(Keywords::FLYING))
            .abilities(&[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CastSpells(Filter::AnyOf(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Subtype(Subtype::Dragon),
                ])),
                when: When::AsInstant,
            })]),
        Printed::DynamicSoar.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), yours()]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3))]),
    ],
);
