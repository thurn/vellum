// Generated from the card store by `just card header`: notes go below the end marker.
//! Full Steam Ahead {3}{G}{G}
//! Sorcery
//!
//! Until end of turn, each creature you control gets +2/+2 and gains trample and "This creature
//! can't be blocked by more than one creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKED_BY_ONE: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(1));

pub static CARD: CardDef = Printed::FullSteamAhead
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature_you_control()),
        &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::grant(0),
        ],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::rule_change(&BLOCKED_BY_ONE)])
    .card();
