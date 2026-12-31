// Generated from the card store by `just card header`: notes go below the end marker.
//! Dub {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2, has first strike, and is a Knight in addition to its other types.
//! (It deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dub
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddSubtype(Subtype::Knight),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dub makes Scryb Sprites a 3/3 Faerie Knight with first strike")
                .interaction(&[Card::ScrybSprites])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::ScrybSprites],
                )
                .hand(P0, &[Card::Dub])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Dub),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::ScrybSprites),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 16_384, 32_768, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(257),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((3, 3)),
                        },
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::ScrybSprites),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 16_384, 32_768, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(257),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((3, 3)),
                        },
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::ScrybSprites,
                        token: false,
                        power: 3,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P0,
                        card: Card::ScrybSprites,
                        subtype: vellum_card::Subtype::Knight,
                        has: true,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P0,
                        card: Card::ScrybSprites,
                        subtype: vellum_card::Subtype::Faerie,
                        has: true,
                    }),
                ]),
        ];
}
