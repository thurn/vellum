// Generated from the card store by `just card header`: notes go below the end marker.
//! Detritivore {2}{R}{R}
//! Creature — Lhurgoyf, */*
//!
//! Detritivore's power and toughness are each equal to the number of nonbasic land cards in your
//! opponents' graveyards.
//! Suspend X—{X}{3}{R}. X can't be 0. (Rather than cast this card from your hand, you may pay
//! {X}{3}{R} and exile it with X time counters on it. At the beginning of your upkeep, remove a
//! time counter. When the last is removed, you may cast it without paying its mana cost. It has
//! haste.)
//! Whenever a time counter is removed from this card while it's exiled, destroy target nonbasic
//! land.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

const THEIR_NONBASICS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachOpponent,
    nonbasic_land(),
));

pub static CARD: CardDef = Printed::Detritivore
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&THEIR_NONBASICS, &THEIR_NONBASICS)],
        }),
        Ability::suspend_x(mana("{X}{3}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::Time,
            Subject::This,
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .target(&TargetSpec::permanent(nonbasic_land()))
        .effect(&destroy(target())),
    ])
    .card();
