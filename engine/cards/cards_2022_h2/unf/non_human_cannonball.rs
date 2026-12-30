// Generated from the card store by `just card header`: notes go below the end marker.
//! Non-Human Cannonball {2}{R}
//! Artifact Creature — Clown Robot, 4/3
//!
//! When this creature dies, roll a six-sided die. If the result is 4 or less, this creature deals
//! that much damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NonHumanCannonball
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        Effect::roll_d(6, &[]),
        if_then(
            Condition::Compare(Amount::ThatMany, Comparison::AtMost, Amount::Fixed(4)),
            &Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::ThatMany,
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cannonball: a 4 damages its controller after it died")
            .interaction(&[BOLT])
            .rolls(&[4])
            .battlefield(P0, &[Card::Mountain, Card::NonHumanCannonball])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Card::NonHumanCannonball),
                Resolve,
                Resolve,
                ME.life(16),
            ]),
        Scenario::new("Cannonball: a 5 deals no damage")
            .interaction(&[BOLT])
            .rolls(&[5])
            .battlefield(P0, &[Card::Mountain, Card::NonHumanCannonball])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Card::NonHumanCannonball),
                Resolve,
                Resolve,
                ME.life(20),
            ]),
    ];
}
