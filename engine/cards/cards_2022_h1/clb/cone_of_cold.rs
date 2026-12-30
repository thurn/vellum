// Generated from the card store by `just card header`: notes go below the end marker.
//! Cone of Cold {3}{U}
//! Sorcery
//!
//! Roll a d20.
//! 1—9 | Tap all creatures your opponents control.
//! 10—19 | Tap all creatures your opponents control. Those creatures don't untap during their
//! controllers' next untap steps.
//! 20 | Tap all creatures your opponents control. Those creatures don't untap during their
//! controllers' next untap steps. Until your next turn, creatures your opponents control enter
//! tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);
static ENTER_TAPPED: Replacement = Replacement::enter_tapped(&THEIRS);

pub static CARD: CardDef = Printed::ConeOfCold
    .abilities(&[Ability::spell().effect(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[Effect::Tap(permanents(THEIRS))]),
            row(
                10,
                19,
                &[Effect::Tap(permanents(THEIRS)), skip_next_untap(those())],
            ),
            row(
                20,
                20,
                &[
                    Effect::Tap(permanents(THEIRS)),
                    skip_next_untap(those()),
                    replace_until(&ENTER_TAPPED, Duration::UntilYourNextTurn),
                ],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).says_each_controller()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
