// Generated from the card store by `just card header`: notes go below the end marker.
//! The Naked Time {1}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Search your library for a basic Mountain card, put it onto the battlefield tapped, then
//! shuffle.
//! II — Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains
//! haste until end of turn.
//! III — Sacrifice a land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const YOUR_CREATURE_THIS_TURN: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[creature(), yours()])),
)
.until(Duration::EndOfTurn);

pub static CARD: CardDef = Printed::TheNakedTime
    .abilities(&[
        Ability::chapter(1).effect(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::chapter(2).effect(&grant_trigger(3)),
        Ability::chapter(3).effect(&sacrifice_chosen(you(), Filter::Types(Types::LAND), 1)),
        Ability::triggered(&YOUR_CREATURE_THIS_TURN)
        .effect(&sequence(&[
            add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
            modify(
                Objects::TriggeredOn,
                &[Modification::AddKeywords(Keywords::HASTE)],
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
