// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiger-Dillo {1}{R}
//! Creature — Cat Armadillo, 4/3
//!
//! This creature can't attack or block unless you control another creature with power 4 or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigerDillo
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(4),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tiger-Dillo and The Lion-Turtle each attack on their own condition")
                .battlefield(P0, &[Card::TigerDillo, Card::TheLionTurtle])
                .actions(&[
                    // The Lion-Turtle's power lets Tiger-Dillo attack, and with no Lesson in the
                    // graveyard The Lion-Turtle can't.
                    advance_to(1, TurnStep::DeclareAttackers),
                    ME.deciding(DecisionKind::Attacker, 2),
                    ME.attacks_with(Card::TigerDillo),
                ]),
        ];
}
