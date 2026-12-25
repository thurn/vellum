// Generated from the card store by `just card header`: notes go below the end marker.
//! Malicious Eclipse {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn. If a creature an opponent controls would die this
//! turn, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures that would die: those on the battlefield as they do, whenever they came.
static THEIR_DYING: Filter = Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
    Filter::InZone(Zone::Battlefield),
]);

pub static CARD: CardDef = Printed::MaliciousEclipse
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature()),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
        replace_until(
            &Replacement::put_into(&THEIR_DYING, Zone::Graveyard, Zone::Exile),
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
