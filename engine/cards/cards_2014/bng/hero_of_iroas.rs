// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of Iroas {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Aura spells you cast cost {1} less to cast.
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread dd9e807603aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroOfIroas
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Aura),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
