// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcum's Whistle {3}
//! Artifact
//!
//! {3}, {T}: Choose target non-Wall creature the active player has controlled continuously since
//! the beginning of the turn. That player may pay {X}, where X is that creature's mana value. If
//! they don't pay, the creature attacks this turn if able, and at the beginning of the next end
//! step, destroy it if it didn't attack this turn. Activate only before attackers are declared.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(target()),
    when: When::AsUsual,
};

const UNPAID: Effect = sequence(&[
    change_rule(&MUST_ATTACK, Duration::EndOfTurn),
    delay_with(1, target()),
]);

pub static CARD: CardDef = Printed::ArcumsWhistle
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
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
            .effect(&unless(
                &UNPAID,
                Players::ControllerOf(target()),
                Cost::part(&CostPart::GenericFor(&Amount::ManaValue(target()))),
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::Not(&Condition::Is(carried_object(), Filter::AttackedThisTurn)),
                &destroy(carried_object()),
            ),
        ),
    ])
    .card();
