// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhuge Jin, Wu Strategist {1}{U}{U}
//! Legendary Creature — Human Advisor, 1/1
//!
//! {T}: Target creature can't be blocked this turn. Activate only during your turn, before
//! attackers are declared.
// End of the generated card header.
// Phase draft a4a59a6c10ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhugeJinWuStrategist
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
