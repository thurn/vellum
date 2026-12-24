// Generated from the card store by `just card header`: notes go below the end marker.
//! Joraga Invocation {4}{G}{G}
//! Sorcery
//!
//! Each creature you control gets +3/+3 until end of turn and must be blocked this turn if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MUST_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBeBlocked(those()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::JoragaInvocation
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ),
        change_rule(&MUST_BE_BLOCKED, Duration::EndOfTurn),
    ]))])
    .card();
