// Generated from the card store by `just card header`: notes go below the end marker.
//! Necron Overlord {2}{B}{B}
//! Artifact Creature — Necron Noble, 2/5
//!
//! Relentless March — {X}, {T}, Tap X untapped artifacts you control: Target opponent loses X life.
// End of the generated card header.
// Provisional (unread 00d46845b0f1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecronOverlord
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}"),
        &[
            CostPart::TAP,
            CostPart::tap_x(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        ],
    ))
    .target(&TargetSpec::opponent())
    .effect(&Effect::LoseLife {
        player: target_player(),
        amount: Amount::X,
    })])
    .flavor_words(&[FlavorWord::new(0, "Relentless March")])
    .card();
