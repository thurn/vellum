// Generated from the card store by `just card header`: notes go below the end marker.
//! Sifa Grent {3}{B}{R}
//! Legendary Planeswalker — Sifa, loyalty 4
//!
//! Whenever a creature dies, target opponent loses 1 life and you gain 1 life.
//! +1: Goad up to two target creatures.
//! −6: Each opponent exiles the top two cards of their library. Until end of turn, you may play
//! those cards without paying their mana costs.
//! Sifa Grent can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SifaGrent
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&goad(target())),
        Ability::activated(Cost::loyalty(-6)).effect(&sequence(&[
            exile(top_of_library(&each_opponent(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::FREE.played(),
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
