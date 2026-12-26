// Generated from the card store by `just card header`: notes go below the end marker.
//! Trail of Crumbs {1}{G}
//! Enchantment
//!
//! When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
//! Whenever you sacrifice a Food, you may pay {1}. If you do, look at the top two cards of your
//! library. You may reveal a permanent card from among them and put it into your hand. Put the rest
//! on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TrailOfCrumbs
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Food)),
                )
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &dig(
                    you(),
                    2,
                    Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PERMANENT))),
                    LibraryOrder::Any,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
