// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Kathryn Janeway {3}{G}
//! Legendary Creature — Human Officer, 2/3
//!
//! You may play an additional land on each of your turns.
//! Whenever Captain Janeway or another creature you control enters, that creature explores. (Reveal
//! the top card of your library. Put that card into your hand if it's a land. Otherwise, put a
//! +1/+1 counter on the creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const YOUR_CREATURE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::CaptainKathrynJaneway
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&YOUR_CREATURE).effect(&explore(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
