// Generated from the card store by `just card header`: notes go below the end marker.
//! Shard Phoenix {4}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Sacrifice this creature: It deals 2 damage to each creature without flying.
//! {R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your upkeep.
// End of the generated card header.
// Phase draft 9d1fbd16e38a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(2),
        }),
        Ability::activated(Cost::mana(mana("{R}{R}{R}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
