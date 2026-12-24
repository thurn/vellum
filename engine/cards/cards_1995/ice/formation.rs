// Generated from the card store by `just card header`: notes go below the end marker.
//! Formation {1}{W}
//! Instant
//!
//! Target creature gains banding until end of turn. (Any creatures with banding, and up to one
//! without, can attack in a band. Bands are blocked as a group. If any creatures with banding a
//! player controls are blocking or being blocked by a creature, that player divides that creature's
//! combat damage, not its controller, among any of the creatures it's being blocked by or is
//! blocking.)
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread c4f3e56ad8a7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Formation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::BANDING)],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
