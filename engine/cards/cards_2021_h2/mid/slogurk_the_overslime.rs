// Generated from the card store by `just card header`: notes go below the end marker.
//! Slogurk, the Overslime {1}{G}{U}
//! Legendary Creature — Ooze, 3/3
//!
//! Trample
//! Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on Slogurk.
//! Remove three +1/+1 counters from Slogurk: Return it to its owner's hand.
//! When Slogurk leaves the battlefield, return up to three target land cards from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SlogurkTheOverslime
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::LAND)),
                )
                .whose(Players::You)
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::PlusOne,
            3,
        )]))
        .effect(&return_to_hand(this())),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
