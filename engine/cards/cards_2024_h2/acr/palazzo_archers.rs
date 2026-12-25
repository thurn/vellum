// Generated from the card store by `just card header`: notes go below the end marker.
//! Palazzo Archers {2}{G}
//! Creature — Human Archer, 2/3
//!
//! Reach
//! Whenever a creature with flying attacks you or a planeswalker you control, this creature deals
//! damage equal to its power to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalazzoArchers
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Attacks,
        vellum_card::Subject::A(Filter::All(&[
            creature(),
            Filter::Keywords(Keywords::FLYING),
            Filter::AttackingYouOrYourPlaneswalkers,
        ])),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(that_card()),
        amount: Amount::Power(Objects::This),
    })])
    .card();
