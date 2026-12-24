// Generated from the card store by `just card header`: notes go below the end marker.
//! Joven's Tools {6}
//! Artifact
//!
//! {4}, {T}: Target creature can't be blocked this turn except by Walls.
// End of the generated card header.
// Provisional (unread 0bdb9675115a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JovensTools
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &blocked_by(
                    target(),
                    BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall)),
                ),
                Duration::EndOfTurn,
            ))],
    )
    .card();
