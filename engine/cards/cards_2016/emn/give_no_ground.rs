// Generated from the card store by `just card header`: notes go below the end marker.
//! Give No Ground {3}{W}
//! Instant
//!
//! Target creature gets +2/+6 until end of turn and can block any number of creatures this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiveNoGround
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 6)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlockAnyNumber(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
