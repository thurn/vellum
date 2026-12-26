// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Lurker {3}{B}
//! Creature — Horror, 3/4
//!
//! When this creature enters, you may sacrifice a creature or discard a creature card. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GIVEN: [Cost; 2] = [
    Cost::of_parts(&[CostPart::sacrifice(creature())]),
    Cost::of_parts(&[CostPart::discard(Filter::Types(Types::CREATURE))]),
];

pub static CARD: CardDef = Printed::CryptLurker
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(you(), Cost::of_parts(&[CostPart::OneOf(&GIVEN)])),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
