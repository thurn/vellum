// Generated from the card store by `just card header`: notes go below the end marker.
//! Malicious Malfunction {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn. If a creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DYING: Filter = Filter::All(&[creature(), Filter::InZone(Zone::Battlefield)]);

pub static CARD: CardDef = Printed::MaliciousMalfunction
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature()),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
        replace_until(
            &Replacement::put_into(&DYING, Zone::Graveyard, Zone::Exile),
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
