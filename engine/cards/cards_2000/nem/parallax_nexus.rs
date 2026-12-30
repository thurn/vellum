// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallax Nexus {2}{B}
//! Enchantment
//!
//! Fading 5 (This enchantment enters with five fade counters on it. At the beginning of your
//! upkeep, remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this enchantment: Target opponent exiles a card from their hand.
//! Activate only as a sorcery.
//! When this enchantment leaves the battlefield, each player returns to their hand all cards they
//! own exiled with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParallaxNexus
    .abilities(&[
        Ability::fading(5),
        Ability::fading_upkeep(),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Fade)]))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile_linked(those()),
            ])),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::OwnersPut(&return_to_hand(
            Objects::Matching(
                &Objects::ExiledWithThis,
                Filter::Owned(&Players::EachPlayer),
            ),
        ))),
    ])
    .card();
