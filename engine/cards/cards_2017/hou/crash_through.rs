// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash Through {R}
//! Sorcery
//!
//! Creatures you control gain trample until end of turn. (Each of those creatures can deal excess
//! combat damage to the player or planeswalker it's attacking.)
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashThrough
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Crash Through gives trample to your creatures only")
                .interaction(&[Card::ScrybSprites])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain, Card::GrizzlyBears])
                .hand(P0, &[Card::CrashThrough])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::ScrybSprites])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::CrashThrough),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::GrizzlyBears),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 2, 0, 0, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(2048),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((2, 2)),
                        },
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P1,
                            name: Some(Card::ScrybSprites),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 16_384, 0, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(256),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((1, 1)),
                        },
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
