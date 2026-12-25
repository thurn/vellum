// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazardous Blast {3}{R}
//! Sorcery
//!
//! Hazardous Blast deals 1 damage to each creature your opponents control. Creatures your opponents
//! control can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazardousBlast
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::Fixed(1),
        },
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
