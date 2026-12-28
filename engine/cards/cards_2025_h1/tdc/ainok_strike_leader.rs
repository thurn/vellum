// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Strike Leader {1}{W}
//! Creature — Dog Warrior, 2/2
//!
//! Whenever you attack with this creature and/or your commander, for each opponent, create a 1/1
//! red Goblin creature token that's tapped and attacking that player.
//! Sacrifice this creature: Creature tokens you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::AinokStrikeLeader
    .abilities(&[
        Ability::triggered(&const { Trigger::attack_with_this_or(YOUR_COMMANDER) }).effect(
            &for_each_player(
                each_opponent(),
                &create_tokens_arriving(
                    you(),
                    &GOBLIN,
                    Amount::Fixed(1),
                    Arrival::attacking_that_player(),
                ),
            ),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&GOBLIN]);
