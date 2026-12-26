// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcus Acolyte {G}{W}
//! Creature — Human Cleric Archer, 2/2
//!
//! Reach, lifelink
//! Outlast {G/W} ({G/W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Each other creature you control without a +1/+1 counter on it has outlast {G/W}.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OUTLAST: Ability = Ability::activated(Cost::of(mana("{G/W}"), &[CostPart::TAP]))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))
    .as_a_sorcery();

pub static CARD: CardDef = Printed::ArcusAcolyte
    .keywords(Keywords::LIFELINK.union(Keywords::REACH))
    .abilities(&[
        OUTLAST,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&with_counter(CounterKind::PlusOne)),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[OUTLAST])
    .card();
