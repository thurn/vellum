// Generated from the card store by `just card header`: notes go below the end marker.
//! Airlift Chaplain {2}{W}
//! Creature — Human Cleric, 1/1
//!
//! Flying
//! When this creature enters, mill three cards. You may put a Plains card or a creature card with
//! mana value 3 or less from among the cards milled this way into your hand. If you don't, put a
//! +1/+1 counter on this creature. (To mill a card, put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirliftChaplain
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        sequence(&[
            mill(you(), 3),
            may_choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::All(&[
                        mana_value_at_most(3),
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Plains),
                            Filter::Types(Types::CREATURE),
                        ]),
                    ]),
                ),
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
