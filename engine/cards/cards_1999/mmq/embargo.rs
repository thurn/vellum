// Generated from the card store by `just card header`: notes go below the end marker.
//! Embargo {3}{U}
//! Enchantment
//!
//! Nonland permanents don't untap during their controllers' untap steps.
//! At the beginning of your upkeep, you lose 2 life.
// End of the generated card header.
// Provisional (unread e871e3213ea9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Embargo
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::Not(&Filter::Types(Types::LAND)))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();
