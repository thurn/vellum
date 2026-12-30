// Generated from the card store by `just card header`: notes go below the end marker.
//! Marvo, Deep Operative {3}{U}{B}
//! Legendary Creature — Octopus Rogue, 1/8
//!
//! Whenever Marvo attacks, clash with defending player. (Each clashing player reveals the top card
//! of their library, then puts that card on their choice of the top or bottom. A player wins if
//! their card had a greater mana value.)
//! Whenever you win a clash, draw a card. Then you may cast a spell from your hand with mana value
//! 8 or less without paying its mana cost.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarvoDeepOperative
    .abilities(&[
        whenever_attacks(&Effect::Keyword(&KeywordEffect::Clash {
            opponent: defending_player(),
        })),
        Ability::triggered(&Trigger::wins_clash(Players::You)).effect(&sequence(&[
            draw(you(), 1),
            // The limit is read of the spell that would be cast (see CR 601.3e).
            Effect::MayCast {
                player: you(),
                card: hand_of(&Players::You),
                terms: &CastTerms::FREE,
                free_below: Some(Amount::Fixed(9)),
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: false,
                instead: None,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
