// Generated from the card store by `just card header`: notes go below the end marker.
//! Kefka, Dancing Mad {5}{B}{R}
//! Legendary Creature — Human Wizard, 6/6
//!
//! During your turn, Kefka has indestructible.
//! At the beginning of your end step, exile a card at random from each opponent's graveyard. You
//! may cast any number of spells from among cards exiled this way without paying their mana costs.
//! Then each player who owns a spell you cast this way loses life equal to its mana value.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KefkaDancingMad
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &sequence(&[
                    choose_at_random(graveyard_of(&that_player())),
                    exile(those()),
                ]),
            ),
            Effect::MayCast {
                player: you(),
                card: Objects::ExiledThisWay,
                terms: &CastTerms::FREE,
                free_below: None,
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: true,
                instead: None,
            },
            Effect::ForEachObject {
                objects: those(),
                effect: &Effect::LoseLife {
                    player: Players::OwnerOf(Objects::Each),
                    amount: Amount::ManaValue(Objects::Each),
                },
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
