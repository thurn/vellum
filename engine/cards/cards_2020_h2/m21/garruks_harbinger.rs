// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk's Harbinger {1}{G}{G}
//! Creature — Beast, 4/3
//!
//! Hexproof from black
//! Whenever this creature deals combat damage to a player or planeswalker, look at that many cards
//! from the top of your library. You may reveal a creature card or Garruk planeswalker card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may reveal a creature card or Garruk planeswalker card from among them and put it into
/// your hand."
static REVEALED: Choose = may_reveal_into_hand(Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Subtype(Subtype::Garruk),
    ]),
]));

pub static CARD: CardDef = Printed::GarruksHarbinger
    .keywords(Keywords::HEXPROOF_FROM_BLACK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER).effect(
            &dig_looking(
                you(),
                Amount::Carried,
                Taken::Choose(&REVEALED),
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ),
    ])
    .card();
