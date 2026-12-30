// Generated from the card store by `just card header`: notes go below the end marker.
//! Berserker's Frenzy {2}{R}
//! Instant
//!
//! Cast this spell only before combat or during combat before blockers are declared.
//! Roll two d20 and ignore the lower roll.
//! 1—14 | Choose any number of creatures. They block this turn if able.
//! 15—20 | You choose which creatures block this turn and how those creatures block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "[Those creatures] block this turn if able."
static THEY_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(those()),
    when: When::AsUsual,
};

/// "You choose which creatures block this turn and how those creatures block."
static YOU_CHOOSE_BLOCKS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::ChooseBlocks(Players::You),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::BerserkersFrenzy
    .cast_only_if(&Condition::Any(&[
        during(None, TurnPoint::BeforeStep(TurnStep::BeginningOfCombat)),
        during(None, TurnPoint::InPhaseBefore(TurnStep::DeclareBlockers)),
    ]))
    .abilities(&[Ability::spell().effect(&Effect::roll_highest(
        Amount::Fixed(2),
        20,
        &[Effect::result_table(&[
            row(
                1,
                14,
                &[
                    choose_any_number(you(), permanents(creature()), Prompt::new(Purpose::Choose)),
                    change_rule(&THEY_BLOCK, Duration::EndOfTurn),
                ],
            ),
            row(
                15,
                20,
                &[change_rule(&YOU_CHOOSE_BLOCKS, Duration::EndOfTurn)],
            ),
        ])],
    ))])
    .card();
