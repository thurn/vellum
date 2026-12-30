// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettling Imp {2}{B}
//! Creature — Imp, 1/1
//!
//! {T}: Choose target non-Wall creature the active player has controlled continuously since the
//! beginning of the turn. That creature attacks this turn if able. Destroy it at the beginning of
//! the next end step if it didn't attack this turn. Activate only during an opponent's turn, before
//! attackers are declared.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::NettlingImp
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&Condition::During {
                turn: Some(Players::EachOpponent),
                point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
            })
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Wall)),
                    Filter::Whose(&ACTIVE_PLAYER),
                    Filter::Not(&Filter::CameUnderControlThisTurn),
                ]),
            ))
            .effect(&sequence(&[
                change_rule(&MUST_ATTACK, Duration::EndOfTurn),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::Not(&Condition::Is(carried_object(), Filter::AttackedThisTurn)),
                &destroy(carried_object()),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMP: &str = Card::NettlingImp;

    pub const SCENARIOS: &[Scenario] = &[
        // A tapped creature can't attack, and is destroyed anyway.
        Scenario::new("Nettling Imp destroys a creature that could not attack")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[IMP])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(IMP, 0),
                advance_to(3, TurnStep::Upkeep),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        // The target has to attack, and one that did is not destroyed.
        Scenario::new("Nettling Imp makes its target attack and leaves an attacker alive")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[IMP])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(IMP, 0),
                advance_to(3, TurnStep::Upkeep),
                THEM.controls(Prop::Vanilla, 1),
                ME.life(18),
            ]),
    ];
}
