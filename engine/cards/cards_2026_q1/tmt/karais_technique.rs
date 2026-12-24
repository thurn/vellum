// Generated from the card store by `just card header`: notes go below the end marker.
//! Karai's Technique {1}{W}{B}
//! Sorcery
//!
//! Sneak {W}{B} (You may cast this spell for {W}{B} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Choose one or both —
//! • Target creature gets +3/+3 until end of turn.
//! • Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 9d3a974a01e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaraisTechnique
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(3, 3)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-3, -3)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{W}{B}"))])
    .card();
