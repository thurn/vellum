// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrotic Plague {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "At the beginning of your upkeep, sacrifice this creature."
//! When enchanted creature dies, its controller chooses target creature one of their opponents
//! controls. Return this card from its owner's graveyard to the battlefield attached to that
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::NecroticPlague
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) })
            .target(&TargetSpec::creature_chosen_by_that_player())
            .effect(&put_onto_attached(
                &onto_battlefield_under(this_card_in_graveyard(), you()),
                &Filter::OneOf(&target()),
            )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Necrotic Plague moves between two players' creatures until none is left",
            )
            .interaction(&["Goblin Deathraiders", Card::SejiriMerfolk])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    "Goblin Deathraiders",
                ],
            )
            .hand(P0, &[Card::NecroticPlague])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::SejiriMerfolk])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::NecroticPlague),
                Action::choose(P0, DecisionKind::Target, Card::SejiriMerfolk),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::SejiriMerfolk,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Goblin Deathraiders",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::NecroticPlague),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Goblin Deathraiders"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SejiriMerfolk),
                    count: 1,
                }),
            ]),
        ];
}
