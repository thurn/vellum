// Generated from the card store by `just card header`: notes go below the end marker.
//! Novijen Sages {4}{U}{U}
//! Creature — Human Advisor Mutant, 0/0
//!
//! Graft 4 (This creature enters with four +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {1}, Remove two +1/+1 counters from among creatures you control: Draw a card.
// End of the generated card header.
// Provisional (unread a51f6a32052a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovijenSages
    .abilities(&[
        Ability::graft(4),
        Ability::graft_move(),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_counters_among(
                CounterKind::PlusOne,
                2,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
