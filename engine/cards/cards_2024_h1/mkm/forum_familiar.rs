// Generated from the card store by `just card header`: notes go below the end marker.
//! Forum Familiar {W}
//! Creature — Cat, 1/1
//!
//! Disguise {1}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, return another target permanent you control to its owner's
//! hand and put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForumFamiliar
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
        .effect(&sequence(&[
            return_to_hand(target()),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{W}")))])
    .card();
