// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar Krovod {4}{W}
//! Creature — Beast, 2/5
//!
//! Whenever this creature attacks, another target attacking creature gets +0/+2 until end of turn.
//! Untap that creature.
// End of the generated card header.
// Provisional (unread 1f53907b34fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BazaarKrovod
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(0, 2)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
