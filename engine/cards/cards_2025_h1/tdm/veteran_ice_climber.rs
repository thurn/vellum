// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Ice Climber {1}{U}
//! Creature — Human Scout, 1/3
//!
//! Vigilance
//! This creature can't be blocked.
//! Whenever this creature attacks, up to one target player mills cards equal to this creature's
//! power. (They put that many cards from the top of their library into their graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TargetKind, TriggerEvent};

pub static CARD: CardDef = Printed::VeteranIceClimber
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::This))
            .target(&TargetSpec::up_to_one(TargetKind::Player, Filter::Any))
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Power(Objects::This),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
