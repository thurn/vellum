// Generated from the card store by `just card header`: notes go below the end marker.
//! Excalibur II {1}
//! Legendary Artifact — Equipment
//!
//! Whenever you gain life, put a charge counter on Excalibur II.
//! Equipped creature gets +1/+1 for each charge counter on Excalibur II.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExcaliburIi
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Charge),
                &Amount::Counters(Objects::This, CounterKind::Charge),
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
