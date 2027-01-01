// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Justice {2}{W}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! This turn, whenever an attacking creature deals combat damage to you, it deals that much damage
//! to its controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::HarshJustice
    .cast_only_if(&Condition::All(&[
        during(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ])),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .whose(Players::You)
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::TriggeredOn,
            to: &Recipients::Players(controller_of(Objects::TriggeredOn)),
            amount: Amount::Carried,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The attacker's controller takes the damage it deals to you")
                .at(2, P1, TurnStep::BeginningOfCombat)
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[Card::HarshJustice])
                .actions(&[
                    THEM.attacks_with(Prop::GreenCreature),
                    ME.casts(Card::HarshJustice),
                    advance_to(2, TurnStep::EndOfCombat),
                    ME.life(18),
                    THEM.life(18),
                ]),
        ];
}
