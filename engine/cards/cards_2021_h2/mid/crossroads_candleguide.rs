// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossroads Candleguide {4}
//! Artifact Creature — Scarecrow, 3/4
//!
//! When this creature enters, exile up to one target card from a graveyard.
//! {2}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread e38f578c8551, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrossroadsCandleguide
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile(target())),
        Ability::mana(Cost::mana(mana("{2}")), ManaSet::any_color(1)),
    ])
    .card();
