// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Adventurer {5}{G}
//! Creature — Human, 5/5
//!
//! Veteran Adventurer is also a Cleric, Rogue, Warrior, and Wizard.
//! This spell costs {1} less to cast for each creature in your party.
//! Vigilance
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranAdventurer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Cleric),
                Modification::AddSubtype(Subtype::Rogue),
                Modification::AddSubtype(Subtype::Warrior),
                Modification::AddSubtype(Subtype::Wizard),
            ],
        })
        .everywhere(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VETERAN: &str = Card::VeteranAdventurer;

    pub const SCENARIOS: &[Scenario] = &[
        // One Stonework Packbeast has all four types and still fills one slot of the party, so
        // {5}{G} costs {4}{G}: five of the six Forests.
        Scenario::new("one creature fills one party slot for Veteran Adventurer")
            .interaction(&[Card::StoneworkPackbeast, Card::LlanowarElves])
            .battlefield(
                P0,
                &[
                    Card::StoneworkPackbeast,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[VETERAN, Card::LlanowarElves])
            .actions(&[
                ME.casts(VETERAN),
                Resolve,
                ME.controls(VETERAN, 1),
                // Five tapped, not two as four slots would leave.
                ME.tapped(Card::Forest, 5),
                ME.has_subtype(VETERAN, Subtype::Rogue, true),
                ME.casts(Card::LlanowarElves),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
            ]),
        Scenario::new("Veteran Adventurer is a Cleric card in a graveyard")
            .interaction(&[Card::MiseryCharm])
            .battlefield(P0, &[Card::Swamp])
            .hand(P0, &[Card::MiseryCharm])
            .graveyard(P0, &[VETERAN])
            .actions(&[
                ME.casts(Card::MiseryCharm),
                ME.chooses_form(1),
                Resolve,
                ME.has(Zone::Hand, VETERAN, 1),
            ]),
    ];
}
