// Generated from the card store by `just card header`: notes go below the end marker.
//! Karlov of the Ghost Council {W}{B}
//! Legendary Creature — Spirit Advisor, 2/2
//!
//! Whenever you gain life, put two +1/+1 counters on Karlov.
//! {W}{B}, Remove six +1/+1 counters from Karlov: Exile target creature.
// End of the generated card header.
// Provisional (unread 83276d16a33c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarlovOfTheGhostCouncil
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
        Ability::activated(Cost::of(
            mana("{W}{B}"),
            &[CostPart::remove_n(CounterKind::PlusOne, 6)],
        ))
        .target(&TargetSpec::creature())
        .effect(&exile(target())),
    ])
    .card();
