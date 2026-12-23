// Generated from the card store by `just card header`: notes go below the end marker.
//! Haliya, Guided by Light {2}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever Haliya or another creature or artifact you control enters, you gain 1 life.
//! At the beginning of your end step, draw a card if you've gained 3 or more life this turn.
//! Warp {W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaliyaGuidedByLight
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::ThisOr(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
                yours(),
            ])),
        ))
        .effect(&gain_life(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &draw(you(), 1),
        )),
    ])
    .casting(&[CastingOption::Warp(mana("{W}"))])
    .card();
