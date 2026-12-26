// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Man's Chest {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature an opponent controls
//! When enchanted creature dies, exile cards equal to its power from the top of its owner's
//! library. You may cast spells from among those cards for as long as they remain exiled, and mana
//! of any type can be spent to cast them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadMansChest
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::AttachedTo,
        ))
        .effect(&sequence(&[
            exile(top_of_library_amount(
                &owner_of(Objects::TriggeredOn),
                &Amount::Power(Objects::TriggeredOn),
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.any_mana(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
