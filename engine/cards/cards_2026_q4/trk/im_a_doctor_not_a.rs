// Generated from the card store by `just card header`: notes go below the end marker.
//! I'm a Doctor, Not a . . . {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control. Untap it. Until end of turn, it gets +1/+1
//! and becomes a Doctor. (It loses all other creature types.)
// End of the generated card header.
// Provisional (unread 0669e73da05b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImADoctorNotA
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::SetSubtype(Subtype::Doctor),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
