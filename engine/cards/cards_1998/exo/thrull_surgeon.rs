// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrull Surgeon {1}{B}
//! Creature — Thrull, 1/1
//!
//! {1}{B}, Sacrifice this creature: Look at target player's hand and choose a card from it. That
//! player discards that card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrullSurgeon
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                look_at(you(), hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
    ])
    .card();
