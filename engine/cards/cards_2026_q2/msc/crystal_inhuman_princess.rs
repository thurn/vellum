// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal, Inhuman Princess {1}{R}{G}
//! Legendary Creature — Inhuman Noble Hero, 2/3
//!
//! Flying
//! Whenever you cast a noncreature spell, Crystal deals X damage to each opponent, where X is the
//! number of colors that spell is.
//! {T}: Add {R}, {G}, {W}, or {U}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE: Trigger = Trigger::casts(Players::You, noncreature());

pub static CARD: CardDef = Printed::CrystalInhumanPrincess
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&NONCREATURE)
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::ColorsOf(Objects::TriggeredOn),
            }),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1011,
            amount: 1,
        }),
    ])
    .card();
