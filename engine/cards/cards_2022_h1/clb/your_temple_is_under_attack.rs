// Generated from the card store by `just card header`: notes go below the end marker.
//! Your Temple Is Under Attack {2}{W}
//! Instant
//!
//! Choose one —
//! • Pray for Protection — Creatures you control gain indestructible until end of turn.
//! • Strike a Deal — You and target opponent each draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YourTempleIsUnderAttack
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Pray for Protection")),
        Mode::new(
            &sequence(&[draw(you(), 2), draw(target_player(), 2)]),
            &[TargetSpec::opponent()],
        )
        .costed(ManaCost::NONE, Some("Strike a Deal")),
    ]))])
    .card();
