// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Shield-Bearer {1}{G}
//! Creature — Human Soldier, 2/1
//!
//! Megamorph {3}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, put a +1/+1 counter on another target creature you
//! control.
// End of the generated card header.
// Provisional (unread 1beb6da52459, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianShieldBearer
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{3}{G}")))])
    .card();
