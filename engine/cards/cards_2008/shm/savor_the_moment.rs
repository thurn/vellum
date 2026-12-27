// Generated from the card store by `just card header`: notes go below the end marker.
//! Savor the Moment {1}{U}{U}
//! Sorcery
//!
//! Take an extra turn after this one. Skip the untap step of that turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use vellum_card::KeywordEffect;
use vellum_card::effect::ExtraTurn;

use crate::prelude::*;

static TURN: KeywordEffect = KeywordEffect::ExtraTurn(ExtraTurn {
    player: Players::You,
    rule: &RuleChange {
        players: Players::EachPlayer,
        what: Governed::TakeStep(TurnStep::Untap),
        when: When::Never,
    },
    delayed: None,
});

pub static CARD: CardDef = Printed::SavorTheMoment
    .abilities(&[Ability::spell().effect(&extra_turn_with_rule(&TURN))])
    .card();
