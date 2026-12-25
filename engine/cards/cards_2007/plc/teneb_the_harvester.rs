// Generated from the card store by `just card header`: notes go below the end marker.
//! Teneb, the Harvester {3}{W}{B}{G}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Teneb deals combat damage to a player, you may pay {2}{B}. If you do, put target
//! creature card from a graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (unread a7aca2af238e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TenebTheHarvester
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{B}")),
                if_then(
                    if_you_do(),
                    &put_onto_battlefield(&PutOnto {
                        objects: target(),
                        under: Some(you()),
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                ),
            ])),
    ])
    .card();
