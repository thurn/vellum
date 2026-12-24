// Generated from the card store by `just card header`: notes go below the end marker.
//! The Infamous Cruelclaw {1}{B}{R}
//! Legendary Creature — Weasel Mercenary, 3/3
//!
//! Menace
//! Whenever The Infamous Cruelclaw deals combat damage to a player, exile cards from the top of
//! your library until you exile a nonland card. You may cast that card by discarding a card rather
//! than paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST: Effect = Effect::MayCast {
    player: Players::You,
    card: those(),
    terms: &CastTerms::PLAIN,
    free_below: None,
    copy: false,
    face: CastFace::Up,
    within_x: false,
    any_number: false,
    instead: Some(CastSubstitute::DiscardACard),
};

pub static CARD: CardDef = Printed::TheInfamousCruelclaw
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::ExileUntil {
            player: Players::You,
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &CAST,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
