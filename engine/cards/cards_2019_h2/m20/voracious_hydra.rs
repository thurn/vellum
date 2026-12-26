// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Hydra {X}{G}{G}
//! Creature — Hydra, 0/1
//!
//! Trample
//! This creature enters with X +1/+1 counters on it.
//! When this creature enters, choose one —
//! • Double the number of +1/+1 counters on this creature.
//! • This creature fights target creature you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&double_counters(this(), CounterKind::PlusOne), &[]),
    Mode::new(
        &fight(this(), target()),
        &[TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ]))],
    ),
]);

pub static CARD: CardDef = Printed::VoraciousHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::ENTERS).choosing(&MODAL),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
