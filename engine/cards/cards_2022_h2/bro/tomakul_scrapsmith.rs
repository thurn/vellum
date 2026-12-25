// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomakul Scrapsmith {2}{R}
//! Creature — Human Artificer, 2/1
//!
//! When this creature enters, mill three cards. You may put an artifact card from among the cards
//! milled this way into your hand. If you don't, put a +1/+1 counter on this creature. (To mill a
//! card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomakulScrapsmith
    .abilities(&[when_enters(&sequence(&[
        sequence(&[
            mill(you(), 3),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Types(Types::ARTIFACT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        if_then(
            Condition::Not(&Condition::Did),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
