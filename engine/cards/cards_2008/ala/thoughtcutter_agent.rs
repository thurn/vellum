// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtcutter Agent {U}{B}
//! Artifact Creature — Human Rogue, 1/1
//!
//! {U}{B}, {T}: Target player loses 1 life and reveals their hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtcutterAgent
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                reveal(hand_of(&target_player())),
            ])),
    ])
    .card();
