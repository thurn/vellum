// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Shenanigans {2}{R}
//! Kindred Enchantment — Goblin
//!
//! Whenever another Goblin you control is put into a graveyard from the battlefield, you may have
//! this enchantment deal 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BoggartShenanigans
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&may(you(), &deal_damage_to_any_target(1)))])
    .card();
