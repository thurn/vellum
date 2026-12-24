// Generated from the card store by `just card header`: notes go below the end marker.
//! Cori Mountain Stalwart {1}{R}{W}
//! Creature — Human Monk, 3/3
//!
//! Flurry — Whenever you cast your second spell each turn, this creature deals 2 damage to each
//! opponent and you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoriMountainStalwart
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        },
        gain_life(you(), 2),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card();
