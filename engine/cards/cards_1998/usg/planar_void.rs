// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Void {B}
//! Enchantment
//!
//! Whenever another card is put into a graveyard from anywhere, exile that card.
// End of the generated card header.
// Provisional (unread e41a15cc16dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarVoid
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                vellum_card::Subject::Another(Filter::Any),
            )
            .whose(Players::EachPlayer)
        },
    )
    .effect(&exile(that_card()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Planar Void exiles a dead creature and the spell that killed it")
            .interaction(&[Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::PlanarVoid, "Silvercoat Lion", Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::LightningBolt),
                Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::choose(P0, DecisionKind::TriggerOrder, Card::PlanarVoid),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::LightningBolt),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
            ]),
        Scenario::new("Planar Void destroyed by Allay goes to the graveyard")
            .interaction(&[Card::Allay])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::PlanarVoid, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Allay])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::Allay),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::PlanarVoid),
                    count: 1,
                }),
            ]),
    ];
}
