// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering Titan {4}{G}{G}
//! Creature — Giant, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the total toughness of other
//! creatures you control.
//! Sacrifice a creature with defender: All creatures gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToweringTitan
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Toughness(Objects::Other(&permanents(creature_you_control()))),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::DEFENDER),
        ]))]))
        .effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
