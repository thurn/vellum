// Generated from the card store by `just card header`: notes go below the end marker.
//! Back in Town {X}{2}{B}
//! Sorcery
//!
//! Return X target outlaw creature cards from your graveyard to the battlefield. (Assassins,
//! Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackInTown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Assassin),
                    Filter::Subtype(Subtype::Mercenary),
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Subtype(Subtype::Rogue),
                    Filter::Subtype(Subtype::Warlock),
                ]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
