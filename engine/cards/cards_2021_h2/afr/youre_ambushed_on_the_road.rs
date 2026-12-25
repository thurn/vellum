// Generated from the card store by `just card header`: notes go below the end marker.
//! You're Ambushed on the Road {W}
//! Instant
//!
//! Choose one —
//! • Make a Retreat — Return target creature you control to its owner's hand.
//! • Stand and Fight — Target creature gets +1/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 20bda37cd4e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YoureAmbushedOnTheRoad
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        )
        .costed(ManaCost::NONE, Some("Make a Retreat")),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(1, 3)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Stand and Fight")),
    ]))])
    .card();
