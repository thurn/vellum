// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormbeacon Blade {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0.
//! Whenever equipped creature attacks, draw a card if you control three or more attacking
//! creatures.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::StormbeaconBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo)).effect(
            &if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &draw(you(), 1),
            ),
        ),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
