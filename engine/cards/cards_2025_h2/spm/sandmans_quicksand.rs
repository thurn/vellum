// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandman's Quicksand {1}{B}{B}
//! Sorcery
//!
//! Mayhem {3}{B} (You may cast this card from your graveyard for {3}{B} if you discarded it this
//! turn. Timing rules still apply.)
//! All creatures get -2/-2 until end of turn. If this spell's mayhem cost was paid, creatures your
//! opponents control get -2/-2 until end of turn instead.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All creatures get -2/-2 until end of turn."
static ALL: Effect = modify(
    permanents(creature()),
    &[Modification::ModifyPt(-2, -2)],
    Duration::EndOfTurn,
);

/// "Creatures your opponents control get -2/-2 until end of turn."
static THEIRS: Effect = modify(
    permanents(Filter::All(&[
        creature(),
        Filter::Whose(&Players::EachOpponent),
    ])),
    &[Modification::ModifyPt(-2, -2)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::SandmansQuicksand
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{3}{B}"))])
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Mayhem),
        &THEIRS,
        &ALL,
    ))])
    .card();
