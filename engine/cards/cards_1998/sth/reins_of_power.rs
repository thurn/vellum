// Generated from the card store by `just card header`: notes go below the end marker.
//! Reins of Power {2}{U}{U}
//! Instant
//!
//! Untap all creatures you control and all creatures target opponent controls. You and that
//! opponent each gain control of all creatures the other controls until end of turn. Those
//! creatures gain haste until end of turn.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

static BOTH: [Filter; 2] = [
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&TARGETED)]),
];
static TARGETED: Players = Players::Target(SpecIx::new(0));

/// The creatures of both players, to untap and to give haste.
const fn both() -> Objects {
    permanents(Filter::AnyOf(&BOTH))
}

pub static CARD: CardDef = Printed::ReinsOfPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Untap(both()),
            // The first takes the opponent's creatures, which the second then leaves out, so
            // that neither takes back what the other moved.
            modify(
                permanents(BOTH[1]),
                &[Modification::ControlBy(&Players::You)],
                Duration::EndOfTurn,
            ),
            modify(
                Objects::ExceptThose(&const { permanents(creature_you_control()) }),
                &[Modification::ControlBy(&TARGETED)],
                Duration::EndOfTurn,
            ),
            modify(
                both(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
