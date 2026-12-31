// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Slug {1}{B}
//! Creature — Slug, 1/1
//!
//! {5}: At the beginning of your next upkeep, choose a basic land type. This creature gains
//! landwalk of the chosen type until the end of that turn. (It can't be blocked as long as
//! defending player controls a land of that type.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantSlug
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}"))).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
            &modify_by_choice(
                this(),
                &[
                    Modification::AddKeywords(Keywords::PLAINSWALK),
                    Modification::AddKeywords(Keywords::ISLANDWALK),
                    Modification::AddKeywords(Keywords::SWAMPWALK),
                    Modification::AddKeywords(Keywords::MOUNTAINWALK),
                    Modification::AddKeywords(Keywords::FORESTWALK),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
