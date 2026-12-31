// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Haven Outfitter {1}{W}
//! Creature — Kor Artificer Ally, 2/2
//!
//! Equipped creatures you control get +1/+1.
//! Whenever an equipped creature you control dies, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_CREATURES_YOU_CONTROL: Filter =
    Filter::All(&[creature_you_control(), Filter::Equipped]);
const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(EQUIPPED_CREATURES_YOU_CONTROL),
);

pub static CARD: CardDef = Printed::StoneHavenOutfitter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(EQUIPPED_CREATURES_YOU_CONTROL),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Stone Haven Outfitter draws when an equipped creature dies to Lightning Bolt",
    )
    .interaction(&[Card::LightningBolt, Card::SwiftfootBoots])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Stone Haven Outfitter",
            "Mountain",
            "Mountain",
            "Swiftfoot Boots",
            "Silvercoat Lion",
        ],
    )
    .hand(P0, &["Lightning Bolt"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::activate(P0, "Swiftfoot Boots", 1),
        Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, "Lightning Bolt"),
        Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Lightning Bolt"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Silvercoat Lion"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: None,
            count: 1,
        }),
    ])];
}
