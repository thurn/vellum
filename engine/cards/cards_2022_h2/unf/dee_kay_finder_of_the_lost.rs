// Generated from the card store by `just card header`: notes go below the end marker.
//! Dee Kay, Finder of the Lost {1}{U}{B}
//! Legendary Creature — Zombie Employee, 1/4
//!
//! When Dee Kay enters, open an Attraction.
//! Whenever you roll a 2, each opponent loses 1 life and you gain 1 life.
//! Whenever you roll a 4, you may tap or untap target artifact or creature.
//! Whenever you roll a 6, return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeeKayFinderOfTheLost
    .abilities(&[
        when_enters(&open_attractions(you(), 1)),
        Ability::triggered(&Trigger::rolled_value(Players::You, 2)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::triggered(&Trigger::rolled_value(Players::You, 4))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ])))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
        Ability::triggered(&Trigger::rolled_value(Players::You, 6))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
