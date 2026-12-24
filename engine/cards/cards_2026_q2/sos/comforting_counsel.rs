// Generated from the card store by `just card header`: notes go below the end marker.
//! Comforting Counsel {1}{G}
//! Enchantment
//!
//! Whenever you gain life, put a growth counter on this enchantment.
//! As long as there are five or more growth counters on this enchantment, creatures you control get
//! +3/+3.
// End of the generated card header.
// Provisional (unread fe14a074880b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComfortingCounsel
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::Growth,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Growth),
                Comparison::AtLeast,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();
