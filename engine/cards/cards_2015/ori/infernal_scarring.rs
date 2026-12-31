// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Scarring {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and has "When this creature dies, draw a card."
// End of the generated card header.
// Provisional (unread 4583d1bd22b0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalScarring
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a creature enchanted by Infernal Scarring draws a card when Lightning Bolt kills it",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Swamp",
            "Swamp",
            "Silvercoat Lion",
            "Silvercoat Lion",
            "Silvercoat Lion",
        ],
    )
    .hand(P0, &["Infernal Scarring"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Mountain"])
    .hand(P1, &["Lightning Bolt"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Infernal Scarring"),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P1, "Lightning Bolt"),
        Action::choose(P1, DecisionKind::Target, "Silvercoat Lion"),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Silvercoat Lion"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Lightning Bolt"),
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
