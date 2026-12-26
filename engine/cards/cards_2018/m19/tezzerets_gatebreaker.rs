// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Gatebreaker {4}
//! Artifact
//!
//! When this artifact enters, look at the top five cards of your library. You may reveal a blue or
//! artifact card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
//! {5}{U}, {T}, Sacrifice this artifact: Creatures you control can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsGatebreaker
    .abilities(&[
        when_enters(&dig_choose(
            you(),
            5,
            &may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Colors(Colors::BLUE),
                Filter::Types(Types::ARTIFACT),
            ])),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::activated(Cost::of(
            mana("{5}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
