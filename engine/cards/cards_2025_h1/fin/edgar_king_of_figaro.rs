// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, King of Figaro {4}{U}{U}
//! Legendary Creature — Human Artificer Noble, 4/5
//!
//! When Edgar enters, draw a card for each artifact you control.
//! Two-Headed Coin — The first time you flip one or more coins each turn, those coins come up heads
//! and you win those flips.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgarKingOfFigaro
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::replacing(&Replacement::wins_flips(Players::You).first_each_turn()),
    ])
    .flavor_words(&[FlavorWord::new(1, "Two-Headed Coin")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Edgar, King of Figaro wins both of Two-Headed Giant's coin flips")
                .interaction(&[Card::TwoHeadedGiant])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::EdgarKingOfFigaro, Card::TwoHeadedGiant])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, Card::TwoHeadedGiant),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::TwoHeadedGiant,
                        count: 1,
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::TwoHeadedGiant),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(8),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([
                                0,
                                0,
                                0,
                                0,
                                134_217_728,
                                0,
                                0,
                                0,
                                4096,
                            ]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(32_768),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((4, 4)),
                        },
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 12,
                    }),
                ]),
        ];
}
