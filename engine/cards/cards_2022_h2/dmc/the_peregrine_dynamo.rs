// Generated from the card store by `just card header`: notes go below the end marker.
//! The Peregrine Dynamo {3}
//! Legendary Artifact Creature — Construct, 1/5
//!
//! Haste
//! {1}, {T}: Copy target activated or triggered ability you control from another legendary source
//! that's not a commander. You may choose new targets for the copy. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Activated or triggered ability you control from another legendary source that's not a
/// commander".
const FROM_ANOTHER_LEGEND: TargetSpec = TargetSpec::one(
    TargetKind::Ability,
    Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Not(&Filter::Commander),
    ]),
)
.other();

pub static CARD: CardDef = Printed::ThePeregrineDynamo
    .keywords(Keywords::HASTE)
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&FROM_ANOTHER_LEGEND)
            .effect(&copy_spell(target()))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
