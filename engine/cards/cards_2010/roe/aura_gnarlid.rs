// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Gnarlid {2}{G}
//! Creature — Beast, 2/2
//!
//! Creatures with power less than this creature's power can't block it.
//! This creature gets +1/+1 for each Aura on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraGnarlid
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Aura))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Aura))),
                PtSigns::Plus,
            )],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
