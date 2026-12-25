// Generated from the card store by `just card header`: notes go below the end marker.
//! Imodane, the Pyrohammer {2}{R}{R}
//! Legendary Creature — Human Knight, 4/4
//!
//! Whenever an instant or sorcery spell you control that targets only a single creature deals
//! damage to that creature, Imodane deals that much damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImodaneThePyrohammer
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        vellum_card::Subject::A(Filter::All(&[instant_or_sorcery(), yours()])),
        vellum_card::Dealing::Any,
        vellum_card::DealtTo::SoleTarget(&creature()),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Carried,
    })])
    .card();
