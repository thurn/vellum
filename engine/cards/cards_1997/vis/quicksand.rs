// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksand
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Target attacking creature without flying gets -1/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 0fd422eca23e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quicksand
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
