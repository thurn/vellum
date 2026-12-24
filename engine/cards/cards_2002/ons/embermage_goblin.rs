// Generated from the card store by `just card header`: notes go below the end marker.
//! Embermage Goblin {3}{R}
//! Creature — Goblin Wizard, 1/1
//!
//! When this creature enters, you may search your library for a card named Embermage Goblin, reveal
//! it, put it into your hand, then shuffle.
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 1d697478a8e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbermageGoblin
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Named("Embermage Goblin"),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
