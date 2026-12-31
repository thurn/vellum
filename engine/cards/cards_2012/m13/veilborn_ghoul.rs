// Generated from the card store by `just card header`: notes go below the end marker.
//! Veilborn Ghoul {4}{B}
//! Creature — Zombie, 4/1
//!
//! This creature can't block.
//! Whenever a Swamp you control enters, you may return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 27ff7497cf43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Swamp),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VeilbornGhoul
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("veilbornghoultest2")
        .titled("Veilborn Ghoul returns when a Swamp that Urborg makes enters")
        .interaction(&["Flood Plain", "Urborg, Tomb of Yawgmoth"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Urborg, Tomb of Yawgmoth"])
        .hand(P0, &["Flood Plain"])
        .graveyard(P0, &["Veilborn Ghoul"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::PlayLand {
                player: P0,
                card: "Flood Plain",
            },
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Flood Plain",
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some("Veilborn Ghoul"),
                count: 1,
            }),
        ])];
}
