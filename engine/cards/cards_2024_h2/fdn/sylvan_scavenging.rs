// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Scavenging {1}{G}{G}
//! Enchantment
//!
//! At the beginning of your end step, choose one —
//! • Put a +1/+1 counter on target creature you control.
//! • Create a 3/3 green Raccoon creature token if you control a creature with power 4 or greater.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RACCOON: CardDef = Token::RaccoonToken.card();

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &add_counters(target(), CounterKind::PlusOne, 1),
        &[TargetSpec::permanent(creature_you_control())],
    ),
    Mode::new(
        &if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &create_tokens(you(), &RACCOON, 1),
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::SylvanScavenging
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).choosing(&MODES)])
    .card()
    .creating(&[&RACCOON]);
