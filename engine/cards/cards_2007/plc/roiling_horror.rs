// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Horror {3}{B}{B}
//! Creature — Horror, */*
//!
//! Roiling Horror's power and toughness are each equal to your life total minus the life total of
//! an opponent with the most life.
//! Suspend X—{X}{B}{B}{B}. X can't be 0. (Rather than cast this card from your hand, you may pay
//! {X}{B}{B}{B} and exile it with X time counters on it. At the beginning of your upkeep, remove a
//! time counter. When the last is removed, you may cast it without paying its mana cost. It has
//! haste.)
//! Whenever a time counter is removed from this card while it's exiled, target player loses 1 life
//! and you gain 1 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

/// How far ahead of the opponent with the most life you are, below zero while behind.
const LEAD: Amount = Amount::Difference(
    &Amount::Life(Players::You),
    &Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
);

pub static CARD: CardDef = Printed::RoilingHorror
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&LEAD, &LEAD)],
        }),
        Ability::suspend_x(mana("{X}{B}{B}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::Time,
            Subject::This,
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
