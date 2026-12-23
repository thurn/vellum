// Generated from the card store by `just card header`: notes go below the end marker.
//! Ostrich-Horse {2}{G}
//! Creature — Bird Horse, 3/1
//!
//! When this creature enters, mill three cards. You may put a land card from among them into your
//! hand. If you don't, put a +1/+1 counter on this creature. (To mill three cards, put the top
//! three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static MILL_THEN_TAKE_LAND: Effect = sequence(&[
    mill(you(), 3),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Types(Types::LAND)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &add_counters(this(), CounterKind::PlusOne, 1),
    ),
]);

pub static CARD: CardDef = Printed::OstrichHorse
    .abilities(&[when_enters(&MILL_THEN_TAKE_LAND)])
    .card();
