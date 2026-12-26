// Generated from the card store by `just card header`: notes go below the end marker.
//! Academic Dispute {R}
//! Instant
//!
//! Target creature blocks this turn if able. You may have it gain reach until end of turn.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::AcademicDispute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn),
            may(
                you(),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::REACH)],
                    Duration::EndOfTurn,
                ),
            ),
            learn(),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
