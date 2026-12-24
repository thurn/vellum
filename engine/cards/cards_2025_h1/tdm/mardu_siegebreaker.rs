// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Siegebreaker {1}{R}{W}{B}
//! Creature — Human Warrior, 4/4
//!
//! Deathtouch, haste
//! When this creature enters, exile up to one other target creature you control until this creature
//! leaves the battlefield.
//! Whenever this creature attacks, for each opponent, create a tapped token that's a copy of the
//! exiled card attacking that opponent. At the beginning of your next end step, sacrifice those
//! tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduSiegebreaker
    .keywords(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    .abilities(&[
        when_enters(&exile_until_this_leaves(target()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()).other()),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &create_copies_arriving(
                    you(),
                    exiled_with_this(),
                    Amount::Fixed(1),
                    None,
                    &Arrival::attacking_that_player(),
                ),
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
