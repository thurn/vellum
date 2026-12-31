// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Pyreling {1}{R}
//! Creature — Elemental Lizard, 1/3
//!
//! Whenever a source you control deals noncombat damage to an opponent, this creature gets +1/+0
//! and gains double strike until end of turn. (It deals both first-strike and regular combat
//! damage.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ChandrasPyreling
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            Subject::A(Filter::Whose(&Players::You)),
            Dealing::Noncombat,
            DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Chandra's Pyreling gets double strike when Shock damages an opponent")
                .interaction(&[Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::ChandrasPyreling, Card::Mountain])
                .hand(P0, &[Card::Shock])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Shock),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::ChandrasPyreling),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(8),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 64, 536_870_912, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(32_768),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((2, 3)),
                        },
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::ChandrasPyreling,
                        token: false,
                        power: 2,
                        toughness: 3,
                    }),
                ]),
        ];
}
