// Generated from the card store by `just card header`: notes go below the end marker.
//! Norritt {3}{B}
//! Creature — Imp, 1/1
//!
//! {T}: Untap target blue creature.
//! {T}: Choose target non-Wall creature the active player has controlled continuously since the
//! beginning of the turn. That creature attacks this turn if able. Destroy it at the beginning of
//! the next end step if it didn't attack this turn. Activate only before attackers are declared.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Norritt
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::During {
                turn: None,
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
                delay_with(2, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::Not(&Condition::Is(carried_object(), Filter::AttackedThisTurn)),
                &destroy(carried_object()),
            ),
        ),
    ])
    .card();
