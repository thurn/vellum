// Generated from the card store by `just card header`: notes go below the end marker.
//! Wickerfolk Thresher {3}{G}
//! Artifact Creature — Scarecrow, 5/4
//!
//! Delirium — Whenever this creature attacks, if there are four or more card types among cards in
//! your graveyard, look at the top card of your library. If it's a land card, you may put it onto
//! the battlefield. If you don't put the card onto the battlefield, put it into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickerfolkThresher
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&dig_choose(
            you(),
            1,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::BattlefieldOrHand {
                    tapped: false,
                    only: Types::LAND,
                    your_turn: false,
                },
                different: None,
            },
            LibraryRest::Top,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
