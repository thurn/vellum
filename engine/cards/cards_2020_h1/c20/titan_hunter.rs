// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan Hunter {4}{B}
//! Creature — Human Warrior, 4/5
//!
//! At the beginning of each player's end step, if no creatures died this turn, this creature deals
//! 4 damage to that player.
//! {1}{B}, Sacrifice a creature: You gain 4 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_CREATURE_DIED: Condition = Condition::Compare(
    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtMost,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::TitanHunter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&NO_CREATURE_DIED)
            .effect(&deal_damage_to(that_player(), 4)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&gain_life(you(), 4)),
    ])
    .card();
