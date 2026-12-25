// Generated from the card store by `just card header`: notes go below the end marker.
//! Raze to the Ground {2}{R}
//! Sorcery
//!
//! This spell can't be countered.
//! Destroy target artifact. If its mana value was 1 or less, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazeToTheGround
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&if_else(
                Condition::Is(target(), mana_value_at_most(1)),
                &sequence(&[destroy(target()), draw(you(), 1)]),
                &destroy(target()),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
