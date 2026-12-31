// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri, Forged in Fury {4}{R}{W}
//! Legendary Creature — Kor Artificer, 5/4
//!
//! Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
//! Whenever an equipped creature you control attacks, exile the top card of your library. You may
//! play that card this turn. You may cast Equipment spells this way without paying their mana
//! costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

pub static CARD: CardDef = Printed::NahiriForgedInFury
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[EQUIPMENT, yours()])),
        ))),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::All(&[Filter::Equipped, creature(), yours()])),
        ))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_play_free_for(
                you(),
                those(),
                Duration::EndOfTurn,
                &CastTerms::PLAIN.played().worded_this_turn(),
                &EQUIPMENT,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Player 0's one land pays to equip a creature, and that creature attacks. Nahiri herself has
    /// no Equipment, so one card is exiled.
    const ATTACK: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                Card::NahiriForgedInFury,
                Prop::Vanilla,
                Prop::Equipment,
                Card::Plains,
            ],
        )
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        ATTACK
            .titled("Nahiri lets an Equipment she exiled be cast without paying its mana cost")
            .library(P0, &[Prop::Equipment, Card::Island, Card::Island])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                Resolve,
                ME.has(Zone::Exile, Prop::Equipment, 1),
                advance_to(1, TurnStep::PostcombatMain),
                Action::Cast {
                    player: P0,
                    card: Prop::Equipment,
                    face: FaceIx::FRONT,
                    costs: Castings::FREE,
                },
                Resolve,
                ME.controls(Prop::Equipment, 2),
                ME.tapped(Card::Plains, 1),
            ]),
        ATTACK
            .titled("Nahiri lets a land she exiled be played")
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                Resolve,
                ME.has(Zone::Exile, Card::Island, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.plays(Card::Island),
                ME.controls(Card::Island, 1),
                ME.has(Zone::Exile, Card::Island, 0),
            ]),
        Scenario::new("Equipped creatures reduce the cost of Nahiri, Forged in Fury")
            .interaction(&[
                Card::SwiftfootBoots,
                Card::TheReaverCleaver,
                Card::LightningGreaves,
                Card::SwordOfFeastAndFamine,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Plains,
                    Card::SwiftfootBoots,
                    Card::TheReaverCleaver,
                    Card::LightningGreaves,
                    Card::SwordOfFeastAndFamine,
                ],
            )
            .hand(P0, &[Card::NahiriForgedInFury])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::NahiriForgedInFury),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
            ]),
    ];
}
