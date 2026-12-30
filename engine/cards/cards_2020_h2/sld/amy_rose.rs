// Generated from the card store by `just card header`: notes go below the end marker.
//! Amy Rose {2}{R}{W}
//! Legendary Creature — Hedgehog Warrior, 3/3
//!
//! Haste
//! Whenever Amy Rose attacks, attach up to one target Equipment to her. Then up to one other target
//! attacking creature gets +X/+0 until end of turn, where X is Amy Rose's power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmyRose
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Subtype(Subtype::Equipment)),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Attacking]),
            )
            .other(),
        ])
        .effect(&sequence(&[
            attach(target(), this()),
            modify(
                nth_target(1),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
