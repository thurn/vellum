// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Charm {U}{B}{R}
//! Instant
//!
//! Choose one —
//! • Return target permanent to its owner's hand.
//! • Target creature gets -4/-4 until end of turn.
//! • Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b5bbfef32b82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrixisCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
