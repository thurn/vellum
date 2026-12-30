// Generated from the card store by `just card header`: notes go below the end marker.
//! The Thirteenth Doctor {1}{G}{U}
//! Legendary Creature — Time Lord Doctor, 2/2
//!
//! Paradox — Whenever you cast a spell from anywhere other than your hand, put a +1/+1 counter on
//! target creature.
//! Team TARDIS — At the beginning of your end step, untap each creature you control with a counter
//! on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheThirteenthDoctor
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .flavor_words(&[
        FlavorWord::new(0, "Paradox"),
        FlavorWord::new(1, "Team TARDIS"),
    ])
    .card();
