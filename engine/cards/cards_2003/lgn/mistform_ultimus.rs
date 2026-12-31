// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Ultimus {3}{U}
//! Legendary Creature — Illusion, 3/3
//!
//! Mistform Ultimus is every creature type (even if this card isn't on the battlefield).
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The card store's type line and text give the printed face every creature type (CR 604.3), so
// there is no ability to list.
pub static CARD: CardDef = Printed::MistformUltimus.card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Goblin Chieftain boosts Mistform Ultimus")
        .interaction(&[Card::GoblinChieftain])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::MistformUltimus, Card::GoblinChieftain])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: Card::MistformUltimus,
                token: false,
                power: 4,
                toughness: 4,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(Card::MistformUltimus),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(2),
                    types: vellum_card::Types(4),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                    all_creature_types: true,
                    keywords: vellum_card::Keywords(4),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((4, 4)),
                },
            }),
        ])];
}
