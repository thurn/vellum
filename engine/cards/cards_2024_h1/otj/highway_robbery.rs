// Generated from the card store by `just card header`: notes go below the end marker.
//! Highway Robbery {1}{R}
//! Sorcery
//!
//! You may discard a card or sacrifice a land. If you do, draw two cards.
//! Plot {1}{R} (You may pay {1}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighwayRobbery
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::OneOf(&[
                    Cost::of_parts(&[CostPart::discard(Filter::Any)]),
                    Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::LAND))]),
                ])]),
            ),
            if_then(if_you_do(), &draw(you(), 2)),
        ])),
        Ability::plot(mana("{1}{R}")),
    ])
    .card();
