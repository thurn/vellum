// Generated from the card store by `just card header`: notes go below the end marker.
//! Shark Shredder, Killer Clone {2}{B}{B}
//! Legendary Creature — Shark Octopus Ninja, 4/4
//!
//! Sneak {3}{B}{B}
//! First strike
//! Whenever Shark Shredder deals combat damage to a player, put up to one target creature card from
//! that player's graveyard onto the battlefield under your control. It enters tapped and attacking
//! that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SharkShredderKillerClone
    .keywords(Keywords::FIRST_STRIKE)
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{3}{B}{B}"))])
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::up_to_one(TargetKind::GraveyardCard, creature())
                    .that_player_controls(),
            )
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: true,
                linked: false,
                attacking: Some(Attacking::ThatPlayer),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
