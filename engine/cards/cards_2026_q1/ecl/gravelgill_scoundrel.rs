// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravelgill Scoundrel {1}{U}
//! Creature — Merfolk Rogue, 1/3
//!
//! Vigilance
//! Whenever this creature attacks, you may tap another untapped creature you control. If you do,
//! this creature can't be blocked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_UNTAPPED_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::Tapped),
    Filter::Not(&Filter::OneOf(&Objects::This)),
]));

pub static CARD: CardDef = Printed::GravelgillScoundrel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[whenever_attacks(&sequence(&[
        may_choose(
            you(),
            OTHER_UNTAPPED_CREATURES,
            Prompt::new(Purpose::Choose).most(1),
        ),
        Effect::Tap(those()),
        if_then(
            if_you_do(),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
