// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise from the Wreck {2}{G}
//! Sorcery
//!
//! Return up to one target creature card, up to one target Mount card, up to one target Vehicle
//! card, and up to one target creature card with no abilities from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseFromTheWreck
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Mount), yours()]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::NoAbilities, yours()]),
            ),
        ])
        .effect(&return_to_hand(Objects::And(
            &Objects::And(&nth_target(0), &nth_target(1)),
            &Objects::And(&nth_target(2), &nth_target(3)),
        )))])
    .card();
