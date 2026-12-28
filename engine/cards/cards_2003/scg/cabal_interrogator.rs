// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Interrogator {1}{B}
//! Creature — Zombie Wizard, 1/1
//!
//! {X}{B}, {T}: Target player reveals X cards from their hand and you choose one of them. That
//! player discards that card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalInterrogator
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::ChooseCards {
                    player: target_player(),
                    among: hand_of(&target_player()),
                    count: Amount::X,
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                reveal(those()),
                choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                discard_cards(those()),
            ])),
    ])
    .card();
