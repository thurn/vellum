// Generated from the card store by `just card header`: notes go below the end marker.
//! Alley Evasion {W}
//! Instant
//!
//! Choose one —
//! • Target creature you control gets +1/+2 until end of turn.
//! • Return target creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread d420732fe88c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlleyEvasion
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(1, 2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        ),
    ]))])
    .card();
