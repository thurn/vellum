// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeon Chronicler {3}{U}{U}
//! Creature — Avatar, */*
//!
//! Aeon Chronicler's power and toughness are each equal to the number of cards in your hand.
//! Suspend X—{X}{3}{U}. X can't be 0.
//! Whenever a time counter is removed from this card while it's exiled, draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

const YOUR_HAND: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef = Printed::AeonChronicler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&YOUR_HAND, &YOUR_HAND)],
        }),
        Ability::suspend_x(mana("{X}{3}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::Time,
            Subject::This,
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .effect(&draw(you(), 1)),
    ])
    .card();
