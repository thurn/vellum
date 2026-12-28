// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Slash {1}{B}{B}
//! Enchantment
//!
//! {B}, Sacrifice a creature: Target opponent reveals their hand. You choose a card from it. That
//! player discards that card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSlash
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::sacrifice(creature())]))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
    ])
    .card();
