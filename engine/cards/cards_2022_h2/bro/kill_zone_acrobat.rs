// Generated from the card store by `just card header`: notes go below the end marker.
//! Kill-Zone Acrobat {2}{B}
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this
//! creature gains flying until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillZoneAcrobat
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(
                you(),
                Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
            ),
        ),
        if_then(
            Condition::Did,
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
