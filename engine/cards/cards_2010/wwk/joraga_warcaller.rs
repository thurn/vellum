// Generated from the card store by `just card header`: notes go below the end marker.
//! Joraga Warcaller {G}
//! Creature — Elf Warrior, 1/1
//!
//! Multikicker {1}{G} (You may pay an additional {1}{G} any number of times as you cast this
//! spell.)
//! This creature enters with a +1/+1 counter on it for each time it was kicked.
//! Other Elf creatures you control get +1/+1 for each +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoragaWarcaller
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::TimesKicked),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Counters(Objects::This, CounterKind::PlusOne),
                &Amount::Counters(Objects::This, CounterKind::PlusOne),
            )],
        }),
    ])
    .casting(&[CastingOption::Multikicker(mana("{1}{G}"))])
    .card();
