// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellcarver Demon {3}{B}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! Whenever this creature deals combat damage to a player, sacrifice all other permanents you
//! control and discard your hand. Exile the top six cards of your library. You may cast any number
//! of spells from among cards exiled this way without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellcarverDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::SacrificeChosen {
                player: you(),
                filter: Filter::Types(Types::PERMANENT),
                count: Amount::Count(&Objects::Other(&permanents(Filter::Whose(&Players::You)))),
                distinct_types: Types::NONE,
                other: true,
            },
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            exile(top_of_library(&Players::You, 6)),
            Effect::MayCast {
                player: you(),
                card: those(),
                terms: &CastTerms::FREE,
                free_below: None,
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: true,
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
