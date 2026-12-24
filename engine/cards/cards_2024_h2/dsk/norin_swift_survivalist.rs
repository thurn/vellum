// Generated from the card store by `just card header`: notes go below the end marker.
//! Norin, Swift Survivalist {R}
//! Legendary Creature — Human Coward, 2/1
//!
//! Norin can't block.
//! Whenever a creature you control becomes blocked, you may exile it. You may play that card from
//! exile this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLOCKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::NorinSwiftSurvivalist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(this()),
            when: When::Never,
        }),
        Ability::triggered(&BLOCKED).effect(&may(
            you(),
            &sequence(&[
                exile(that_card()),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
