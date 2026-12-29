// Generated from the card store by `just card header`: notes go below the end marker.
//! Firdoch Core {3}
//! Kindred Artifact — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! {T}: Add one mana of any color.
//! {4}: This artifact becomes a 4/4 artifact creature until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirdochCore
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
