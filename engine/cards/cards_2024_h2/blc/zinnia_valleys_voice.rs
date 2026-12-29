// Generated from the card store by `just card header`: notes go below the end marker.
//! Zinnia, Valley's Voice {U}{R}{W}
//! Legendary Creature — Bird Bard, 1/3
//!
//! Flying
//! Zinnia gets +X/+0, where X is the number of other creatures you control with base power 1.
//! Creature spells you cast gain offspring {2} as you cast them. (You may pay an additional {2} as
//! you cast a creature spell. If you do, when that creature enters, create a 1/1 token copy of it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZinniaValleysVoice
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    base_power_is(1),
                ])))),
                &Amount::Fixed(0),
            )],
        }),
        Ability::rule_change(&RuleChange::spells_gain_offspring(creature(), mana("{2}"))),
    ])
    .grants(&[Ability::offspring()])
    .excepts(&[CopyException::ONE_ONE])
    .card();
