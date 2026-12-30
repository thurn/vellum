// Generated from the card store by `just card header`: notes go below the end marker.
//! Rising Waters {3}{U}
//! Enchantment
//!
//! Lands don't untap during their controllers' untap steps.
//! At the beginning of each player's upkeep, that player untaps a land they control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RisingWaters
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::Types(Types::LAND))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                choose(
                    that_player(),
                    permanents_controlled_by(
                        &Players::ThatPlayer,
                        // Only a tapped permanent can be untapped (see CR 701.26b).
                        Filter::All(&[Filter::Types(Types::LAND), Filter::Tapped]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::Untap(those()),
            ]),
        ),
    ])
    .card();
