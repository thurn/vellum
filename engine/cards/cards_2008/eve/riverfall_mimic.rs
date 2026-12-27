// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverfall Mimic {1}{U/R}
//! Creature — Shapeshifter, 2/1
//!
//! Whenever you cast a spell that's both blue and red, this creature has base power and toughness
//! 3/3 until end of turn and can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Filter = Filter::All(&[Filter::Colors(Colors::BLUE), Filter::Colors(Colors::RED)]);

pub static CARD: CardDef = Printed::RiverfallMimic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, BOTH)).effect(&sequence(&[
            modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(3),
                    &Amount::Fixed(3),
                )],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
