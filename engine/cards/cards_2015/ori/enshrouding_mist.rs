// Generated from the card store by `just card header`: notes go below the end marker.
//! Enshrouding Mist {W}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn. Prevent all damage that would be dealt to it this
//! turn. If it's renowned, untap it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnshroudingMist
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            prevent_all_damage(target()),
            if_then(Condition::Renowned(target()), &Effect::Untap(target())),
        ]))])
    .card();
