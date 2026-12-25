// Generated from the card store by `just card header`: notes go below the end marker.
//! Undergrowth Recon {1}{G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, return target land card from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::UndergrowthRecon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
