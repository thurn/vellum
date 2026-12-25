// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabaretti Ascendancy {R}{G}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, look at the top card of your library. If it's a creature or
//! planeswalker card, you may reveal it and put it into your hand. If you don't put the card into
//! your hand, you may put it on the bottom of your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK_THEN_TAKE: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(
            &those(),
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    reveal(those()),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &may(
            you(),
            &put_into_library(top_of_library(&you(), 1), LibraryPosition::Bottom),
        ),
    ),
]);

pub static CARD: CardDef = Printed::CabarettiAscendancy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&LOOK_THEN_TAKE),
    ])
    .card();
