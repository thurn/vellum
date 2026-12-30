// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue Class {U}{B}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever a creature you control deals combat damage to a player, exile the top card of that
//! player's library face down. You may look at it for as long as it remains exiled.
//! {1}{U}{B}: Level 2
//! Creatures you control have menace.
//! {2}{U}{B}: Level 3
//! You may play cards exiled with this Class, and you may spend mana as though it were mana of any
//! color to cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RogueClass
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            vellum_card::Subject::A(creature_you_control()),
            Players::EachPlayer,
            true,
        ))
        .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinkedSeenBy {
                cards: top_of_library(&Players::ThatPlayer, 1),
                viewer: Players::You,
            },
        ))),
        Ability::level(2, Cost::mana(mana("{1}{U}{B}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{2}{U}{B}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayExiledWithThis,
            when: When::AsUsual,
        })
        .at_class_level(3),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLASS: &str = Card::RogueClass;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("play a card that the Class exiled, for mana of any color")
                .interaction(&[Card::UndergroundSea])
                .battlefield(
                    P0,
                    &[
                        CLASS,
                        Prop::Vanilla,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                    ],
                )
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Prop::Flier, Card::Forest, Card::Forest, Card::Forest])
                .actions(&[
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.has(Zone::Exile, Prop::Flier, 1),
                    ME.activates(CLASS, 1),
                    Resolve,
                    ME.activates(CLASS, 3),
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts(Prop::Flier),
                    Resolve,
                    ME.controls(Prop::Flier, 1),
                ]),
        ];
}
