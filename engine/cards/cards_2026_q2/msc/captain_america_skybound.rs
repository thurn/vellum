// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Skybound {3}{W}{W}
//! Legendary Creature — Human Soldier Hero, 3/5
//!
//! Flying, vigilance
//! Battalion — Whenever Captain America and at least two other creatures attack, put a +1/+1
//! counter on each attacking creature. They gain indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING_CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
};

pub static CARD: CardDef = Printed::CaptainAmericaSkybound
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&sequence(&[
            add_counters(ATTACKING_CREATURES, CounterKind::PlusOne, 1),
            modify(
                ATTACKING_CREATURES,
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
