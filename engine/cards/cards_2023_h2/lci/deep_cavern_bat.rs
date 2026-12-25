// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep-Cavern Bat {1}{B}
//! Creature — Bat, 1/1
//!
//! Flying, lifelink
//! When this creature enters, look at target opponent's hand. You may exile a nonland card from it
//! until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepCavernBat
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_until_this_leaves(those()),
        ]))])
    .card();
