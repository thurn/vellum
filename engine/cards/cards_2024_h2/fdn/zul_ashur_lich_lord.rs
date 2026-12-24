// Generated from the card store by `just card header`: notes go below the end marker.
//! Zul Ashur, Lich Lord {1}{B}
//! Legendary Creature — Zombie Warlock, 2/2
//!
//! Ward—Pay 2 life. (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays 2 life.)
//! {T}: You may cast target Zombie creature card from your graveyard this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZulAshurLichLord
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(2)])),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                Filter::Subtype(Subtype::Zombie),
                yours(),
            ])))
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
