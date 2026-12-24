// Generated from the card store by `just card header`: notes go below the end marker.
//! Unidentified Hovership {1}{W}{W}
//! Artifact — Vehicle, 2/2
//!
//! Flying
//! When this Vehicle enters, exile up to one target creature with toughness 5 or less.
//! When this Vehicle leaves the battlefield, the exiled card's owner manifests dread.
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnidentifiedHovership
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), toughness_at_most(5)]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&manifest_dread(Players::OwnerOf(
            Objects::ExiledWithThis,
        ))),
        Ability::crew(1),
    ])
    .card();
