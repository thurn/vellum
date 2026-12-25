// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamity's Wake {1}{W}
//! Instant
//!
//! Exile all graveyards. Players can't cast noncreature spells this turn. Exile Calamity's Wake.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalamitysWake
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        }),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
