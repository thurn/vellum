// Generated from the card store by `just card header`: notes go below the end marker.
//! Slickshot Lockpicker {2}{U}
//! Creature — Human Rogue, 2/3
//!
//! When this creature enters, target instant or sorcery card in your graveyard gains flashback
//! until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from
//! your graveyard for its flashback cost. Then exile it.)
//! Plot {2}{U} (You may pay {2}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlickshotLockpicker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&gain_flashback(target())),
        Ability::plot(mana("{2}{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
