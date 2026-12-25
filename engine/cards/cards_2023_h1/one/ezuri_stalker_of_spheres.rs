// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezuri, Stalker of Spheres {2}{G}{U}
//! Legendary Creature — Phyrexian Elf Warrior, 3/3
//!
//! When Ezuri enters, you may pay {3}. If you do, proliferate twice.
//! Whenever you proliferate, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzuriStalkerOfSpheres
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{3}")),
            if_then(
                if_you_do(),
                &sequence(&[Effect::Proliferate, Effect::Proliferate]),
            ),
        ])),
        Ability::triggered(&Trigger::proliferates(Players::You)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
