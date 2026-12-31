// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph {6}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Whenever a creature dealt damage by this creature this turn dies, put that card onto the
//! battlefield under your control at the beginning of the next end step. Sacrifice the creature
//! when you lose control of this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::Seraph
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&DAMAGED_CREATURE_DIES)
            .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                put_onto_battlefield(&onto_battlefield_under(carried_object(), you())),
                delay_with(2, those()),
            ]),
        ),
        Ability::triggered(&Trigger::NEXT_LOST).effect(&sacrifice(Objects::CarriedYouControl)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Seraph and Sengir Vampire kill each other and both still trigger")
                .interaction(&[Card::SengirVampire])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Seraph"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Sengir Vampire"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, "Seraph"),
                    Action::choose(P1, DecisionKind::Blocker, "Sengir Vampire"),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 4,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Seraph"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Sengir Vampire"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Sengir Vampire",
                        count: 1,
                    }),
                ]),
        ];
}
