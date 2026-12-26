// Generated from the card store by `just card header`: notes go below the end marker.
//! Discovery {1}{U/B}
//! Sorcery
//!
//! Surveil 2, then draw a card. (To surveil 2, look at the top two cards of your library, then put
//! any number of them into your graveyard and the rest on top of your library in any order.)
//!
//! Dispersal {3}{U}{B}
//! Instant
//!
//! Each opponent returns a nonland permanent they control with the greatest mana value among
//! permanents they control to its owner's hand, then discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const PERMANENT_TYPES: Types = Types::CREATURE
    .union(Types::ARTIFACT)
    .union(Types::ENCHANTMENT)
    .union(Types::LAND)
    .union(Types::PLANESWALKER)
    .union(Types::BATTLE);
const GREATEST: Filter = Filter::All(&[
    nonland(),
    Filter::GreatestOfController(Stat::ManaValue, PERMANENT_TYPES),
]);
pub static CARD: CardDef = card_with_shape(
    Card::DiscoveryDispersal,
    PrintedShape::Discovery,
    &[
        Printed::Discovery.abilities(&[
            Ability::spell().effect(&sequence(&[surveil(you(), 2), draw(you(), 1)])),
        ]),
        Printed::Dispersal.abilities(&[Ability::spell().effect(&sequence(&[
            for_each_player(
                Players::EachOpponent,
                &choose(
                    that_player(),
                    permanents_controlled_by(&that_player(), GREATEST),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            return_to_hand(those()),
            discard(each_opponent(), 1),
        ]))]),
    ],
);
