// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorin, King of Durin's Folk {3}{R}{W}
//! Legendary Creature — Dwarf Noble, 4/4
//!
//! Whenever Thorin or another Dwarf you control enters, create a Treasure token.
//! Other Dwarves you control get +1/+0 for each artifact token you control.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Dwarf),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThorinKingOfDurinsFolk
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dwarf),
            ]))),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
