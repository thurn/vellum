// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Mentor of Heroes {3}{G}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +1: Distribute three +1/+1 counters among one, two, or three target creatures you control.
//! +1: Look at the top four cards of your library. You may reveal an Aura, creature, or
//! planeswalker card from among them and put it into your hand. Put the rest on the bottom of your
//! library in any order.
//! −8: You gain 100 life.
// End of the generated card header.
// Provisional (unread 1c7e701c9527, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjaniMentorOfHeroes
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .range(1, 3),
            )
            .effect(&distribute_counters(CounterKind::PlusOne, 3)),
        Ability::activated(Cost::loyalty(1)).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]))),
            LibraryOrder::Any,
        )),
        Ability::activated(Cost::loyalty(-8)).effect(&gain_life(you(), 100)),
    ])
    .card();
