// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Commander {3}{W}
//! Creature — Human Soldier, */*
//!
//! Benalish Commander's power and toughness are each equal to the number of Soldiers you control.
//! Suspend X—{X}{W}{W}. X can't be 0.
//! Whenever a time counter is removed from this card while it's exiled, create a 1/1 white Soldier
//! creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

static SOLDIER: CardDef = Token::SoldierToken.card();

const YOUR_SOLDIERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Soldier),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::BenalishCommander
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&YOUR_SOLDIERS, &YOUR_SOLDIERS)],
        }),
        Ability::suspend_x(mana("{X}{W}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::Time,
            Subject::This,
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
