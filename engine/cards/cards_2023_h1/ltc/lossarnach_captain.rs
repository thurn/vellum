// Generated from the card store by `just card header`: notes go below the end marker.
//! Lossarnach Captain {3}{W}
//! Creature — Human Soldier, 3/1
//!
//! First strike
//! Whenever this creature or another Human you control enters, tap target creature an opponent
//! controls.
//! At the beginning of your upkeep, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Phase draft 671d7d81e80c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Lossarnach Captain
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef =
    Printed::LossarnachCaptain
        .keywords(Keywords::FIRST_STRIKE)
        .abilities(&[
            Ability::triggered(&TRIGGER_0)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ))
                .effect(&Effect::Tap(target())),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        ])
        .card()
        .creating(&[&HUMAN_SOLDIER]);
