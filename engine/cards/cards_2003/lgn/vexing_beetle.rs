// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Beetle {4}{G}
//! Creature — Insect, 3/3
//!
//! This spell can't be countered.
//! This creature gets +3/+3 as long as no opponent controls a creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Free-for-all: every player but its controller is an opponent, so "no opponent controls a
/// creature" is that there is no creature its controller doesn't control.
static OTHER_PLAYERS_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
    Filter::InZone(Zone::Battlefield),
]));

pub static CARD: CardDef = Printed::VexingBeetle
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&OTHER_PLAYERS_CREATURES),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();
