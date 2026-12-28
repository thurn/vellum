// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatespinner {1}{U}{U}
//! Creature — Human Wizard, 1/2
//!
//! At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or combat
//! phase. The player skips each instance of the chosen step or phase this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The player skips each instance of" this step or phase.
const fn skips(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::ThatPlayer,
        what,
        when: When::Never,
    }
}

static NO_DRAW_STEP: RuleChange = skips(Governed::TakeStep(TurnStep::Draw));
static NO_MAIN_PHASE: RuleChange = skips(Governed::TakePhase(TurnPhase::Main));
static NO_COMBAT_PHASE: RuleChange = skips(Governed::TakePhase(TurnPhase::Combat));

pub static CARD: CardDef = Printed::Fatespinner
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &one_of_by(
                that_player(),
                &[
                    change_rule(&NO_DRAW_STEP, Duration::EndOfTurn),
                    change_rule(&NO_MAIN_PHASE, Duration::EndOfTurn),
                    change_rule(&NO_COMBAT_PHASE, Duration::EndOfTurn),
                ],
            ),
        ),
    ])
    .card();
