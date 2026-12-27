// Generated from the card store by `just card header`: notes go below the end marker.
//! Changeling Berserker {3}{R}
//! Creature — Shapeshifter, 5/3
//!
//! Changeling (This card is every creature type.)
//! Haste
//! Champion a creature (When this enters, sacrifice it unless you exile another creature you
//! control. When this leaves the battlefield, that card returns to the battlefield.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangelingBerserker
    .keywords(Keywords::CHANGELING.union(Keywords::HASTE))
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Types(Types::CREATURE),
        })),
        Ability::champion_return(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
