// Generated from the card store by `just card header`: notes go below the end marker.
//! Reflective Golem {3}
//! Artifact Creature — Golem, 2/3
//!
//! Whenever you cast an instant or sorcery spell that targets only this creature, you may pay {2}.
//! If you do, copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AIMED_HERE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: true,
        },
    ]),
);

pub static CARD: CardDef = Printed::ReflectiveGolem
    .abilities(&[Ability::triggered(&AIMED_HERE).effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
    ]))])
    .card();
