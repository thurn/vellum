// Generated from the card store by `just card header`: notes go below the end marker.
//! Interceptor Mechan {2}{B}{R}
//! Artifact Creature — Robot, 2/2
//!
//! Flying
//! When this creature enters, return target artifact or creature card from your graveyard to your
//! hand.
//! Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InterceptorMechan
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&return_to_hand(target())).target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            yours(),
        ]))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::VOID)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
