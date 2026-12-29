// Generated from the card store by `just card header`: notes go below the end marker.
//! Search for Dagger {1}{W}
//! Enchantment
//!
//! Whenever your commander enters or attacks, look at the top six cards of your library. You may
//! reveal a legendary creature card from among them and put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOUR_COMMANDER: Filter = Filter::All(&[Filter::Owned(&Players::You), Filter::Commander]);
const ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(YOUR_COMMANDER));
const ENTERS_OR_ATTACKS: Trigger = ENTERS.also(&Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(YOUR_COMMANDER),
));

static REVEAL_LEGEND: Choose = may_reveal_into_hand(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Supertypes(Supertypes::LEGENDARY),
]));

pub static CARD: CardDef = Printed::SearchForDagger
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).effect(&dig_choose(
        you(),
        6,
        &REVEAL_LEGEND,
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
