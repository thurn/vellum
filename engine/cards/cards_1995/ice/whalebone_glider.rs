// Generated from the card store by `just card header`: notes go below the end marker.
//! Whalebone Glider {2}
//! Artifact
//!
//! {2}, {T}: Target creature with power 3 or less gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 5e9db73ddf1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhaleboneGlider
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
