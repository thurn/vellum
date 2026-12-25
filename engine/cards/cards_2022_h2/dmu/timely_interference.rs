// Generated from the card store by `just card header`: notes go below the end marker.
//! Timely Interference {U}
//! Instant
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! Target creature gets -1/-0 until end of turn. If this spell was kicked, that creature blocks
//! this turn if able.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TimelyInterference
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, 0)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn),
            ),
            draw(you(), 1),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
