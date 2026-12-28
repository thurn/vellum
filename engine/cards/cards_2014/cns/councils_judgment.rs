// Generated from the card store by `just card header`: notes go below the end marker.
//! Council's Judgment {1}{W}{W}
//! Sorcery
//!
//! Will of the council — Starting with you, each player votes for a nonland permanent you don't
//! control. Exile each permanent with the most votes or tied for most votes.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_YOU_DONT_CONTROL: Filter =
    Filter::All(&[nonland(), Filter::Not(&Filter::Whose(&Players::You))]);

pub static CARD: CardDef = Printed::CouncilsJudgment
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::vote_for_one(permanents(NONLAND_YOU_DONT_CONTROL)),
        exile(those()),
    ]))])
    .card();
