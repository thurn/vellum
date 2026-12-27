// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindclaw Shaman {4}{R}
//! Creature — Lizard Shaman, 2/2
//!
//! When this creature enters, target opponent reveals their hand. You may cast an instant or
//! sorcery spell from among those cards without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindclawShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_cast_free(
                you(),
                cards_in(Zone::Hand, &target_player(), instant_or_sorcery()),
            ),
        ]))])
    .card();
