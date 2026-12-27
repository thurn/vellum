// Generated from the card store by `just card header`: notes go below the end marker.
//! Humble Defector {1}{R}
//! Creature — Human Rogue, 2/1
//!
//! {T}: Draw two cards. Target opponent gains control of this creature. Activate only during your
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HumbleDefector
    .abilities(&[Ability::activated(Cost::TAP)
        .during_your_turn()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            draw(you(), 2),
            modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            ),
        ]))])
    .card();
