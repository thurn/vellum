// Generated from the card store by `just card header`: notes go below the end marker.
//! Mace of the Valiant {2}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each charge counter on this Equipment and has vigilance.
//! (Attacking doesn't cause it to tap.)
//! Whenever a creature you control enters, put a charge counter on this Equipment.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 4150c27b0242, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MaceOfTheValiant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Charge),
                    &Amount::Counters(Objects::This, CounterKind::Charge),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::equip(mana("{3}")),
    ])
    .card();
