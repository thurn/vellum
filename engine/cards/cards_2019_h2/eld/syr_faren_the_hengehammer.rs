// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Faren, the Hengehammer {G}{G}
//! Legendary Creature — Human Knight, 2/2
//!
//! Whenever Syr Faren attacks, another target attacking creature gets +X/+X until end of turn,
//! where X is Syr Faren's power.
// End of the generated card header.
// Provisional (unread 7906e5cebb90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyrFarenTheHengehammer
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
