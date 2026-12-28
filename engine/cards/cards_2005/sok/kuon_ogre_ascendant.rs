// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuon, Ogre Ascendant {B}{B}{B}
//! Legendary Creature — Ogre Monk, 2/4
//!
//! At the beginning of the end step, if three or more creatures died this turn, flip Kuon.
//!
//! Kuon's Essence
//! Legendary Enchantment
//!
//! At the beginning of each player's upkeep, that player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KuonOgreAscendant,
    PrintedShape::KuonOgreAscendant,
    &[
        Printed::KuonOgreAscendant.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&flip(this()))]),
        Printed::KuonsEssence.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .effect(&Effect::SacrificeChosen {
            player: that_player(),
            filter: Filter::Types(Types::CREATURE),
            count: Amount::Fixed(1),
            distinct_types: Types::NONE,
            other: false,
        })]),
    ],
);
