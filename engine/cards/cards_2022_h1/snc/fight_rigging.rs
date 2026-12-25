// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight Rigging {2}{G}
//! Enchantment
//!
//! Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
//! Then if you control a creature with power 7 or greater, you may play the exiled card without
//! paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEVEN_POWER: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        creature(),
        yours(),
        power_at_least(7),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FightRigging
    .abilities(&[
        Ability::hideaway(5),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(SEVEN_POWER, &may_play_free(you(), Objects::ExiledWithThis)),
            ])),
    ])
    .card();
