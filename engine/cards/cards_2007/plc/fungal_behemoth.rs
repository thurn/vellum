// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Behemoth {3}{G}
//! Creature — Fungus, */*
//!
//! Fungal Behemoth's power and toughness are each equal to the number of +1/+1 counters on
//! creatures you control.
//! Suspend X—{X}{G}{G}. X can't be 0. (Rather than cast this card from your hand, you may pay
//! {X}{G}{G} and exile it with X time counters on it. At the beginning of your upkeep, remove a
//! time counter. When the last is removed, you may cast it without paying its mana cost. It has
//! haste.)
//! Whenever a time counter is removed from this card while it's exiled, you may put a +1/+1 counter
//! on target creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

const COUNTERS: Amount = Amount::Counters(permanents(creature_you_control()), CounterKind::PlusOne);

pub static CARD: CardDef = Printed::FungalBehemoth
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&COUNTERS, &COUNTERS)],
        }),
        Ability::suspend_x(mana("{X}{G}{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::Time,
            Subject::This,
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &add_counters(target(), CounterKind::PlusOne, 1),
        )),
    ])
    .card();
