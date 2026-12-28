// Generated from the card store by `just card header`: notes go below the end marker.
//! Retro-Mutation {2}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature is a Turtle with base power and toughness 0/1. It can't attack and loses all
//! abilities. (It also loses all other creature types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetroMutation
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetSubtype(Subtype::Turtle),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                Modification::LoseAllAbilities,
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RETRO: &str = Card::RetroMutation;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the enchanted creature is a 0/1 Turtle that can't attack")
                .battlefield(P0, &[Prop::Flier, Card::Island, Card::Island, Card::Island])
                .hand(P0, &[RETRO])
                .actions(&[
                    ME.casts(RETRO),
                    Resolve,
                    ME.pt(Prop::Flier, 0, 1),
                    ME.has_subtype(Prop::Flier, Subtype::Turtle, true),
                ]),
        ];
}
