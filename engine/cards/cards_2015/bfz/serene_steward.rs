// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Steward {1}{W}
//! Creature — Human Cleric Ally, 2/2
//!
//! Whenever you gain life, you may pay {W}. If you do, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 8063f75c85e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SereneSteward
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay(you(), mana("{W}")),
            if_then(
                if_you_do(),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();
