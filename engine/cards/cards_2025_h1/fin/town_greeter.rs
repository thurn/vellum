// Generated from the card store by `just card header`: notes go below the end marker.
//! Town Greeter {1}{G}
//! Creature — Human Citizen, 1/1
//!
//! When this creature enters, mill four cards. You may put a land card from among them into your
//! hand. If you put a Town card into your hand this way, you gain 2 life. (To mill four cards, a
//! player puts the top four cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MILL_THEN_TAKE_LAND: Effect = sequence(&[
    mill(you(), 4),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Types(Types::LAND)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
    if_then(
        Condition::Is(those(), Filter::Subtype(Subtype::Town)),
        &gain_life(you(), 2),
    ),
]);

pub static CARD: CardDef = Printed::TownGreeter
    .abilities(&[when_enters(&MILL_THEN_TAKE_LAND)])
    .card();
