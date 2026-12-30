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

static TARGETED: Players = Players::Target(SpecIx::new(0));
static MINE: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
static THEIRS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&TARGETED)]);

/// The creatures of both players, to untap and to give haste.
const fn both() -> Objects {
    Objects::And(&const { permanents(MINE) }, &const { permanents(THEIRS) })
}

pub static CARD: CardDef = Printed::ReinsOfPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Untap(both()),
            // The first takes the opponent's creatures, which the second then leaves out, so
            // that neither takes back what the other moved.
            modify(
                permanents(THEIRS),
                &[Modification::ControlBy(&Players::You)],
                Duration::EndOfTurn,
            ),
            modify(
                Objects::ExceptThose(&const { permanents(MINE) }),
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
