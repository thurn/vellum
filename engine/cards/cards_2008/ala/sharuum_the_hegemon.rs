// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharuum the Hegemon {3}{W}{U}{B}
//! Legendary Artifact Creature — Sphinx, 5/5
//!
//! Flying
//! When Sharuum enters, you may return target artifact card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 646e0ff4147e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharuumTheHegemon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_battlefield(target())))])
    .card();
