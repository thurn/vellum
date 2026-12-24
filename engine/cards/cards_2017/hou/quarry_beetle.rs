// Generated from the card store by `just card header`: notes go below the end marker.
//! Quarry Beetle {4}{G}
//! Creature — Insect, 4/5
//!
//! When this creature enters, you may return target land card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread 1b1c33a14b85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuarryBeetle
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_battlefield(target())))])
    .card();
