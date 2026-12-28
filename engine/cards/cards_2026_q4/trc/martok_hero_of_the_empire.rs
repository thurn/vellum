// Generated from the card store by `just card header`: notes go below the end marker.
//! Martok, Hero of the Empire {2}{W}
//! Legendary Creature — Klingon Warrior, 2/2
//!
//! Battlefront — Whenever you attack, put a +1/+1 counter on each of up to X target creatures you
//! control, where X is the number of opponents you attacked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);

pub static CARD: CardDef = Printed::MartokHeroOfTheEmpire
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::up_to_amount(
            &X,
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
