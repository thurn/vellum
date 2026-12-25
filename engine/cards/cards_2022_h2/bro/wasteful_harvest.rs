// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasteful Harvest {2}{G}
//! Instant
//!
//! Mill five cards. You may put a permanent card from among the cards milled this way into your
//! hand. (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastefulHarvest
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 5),
        may_choose(
            you(),
            Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
