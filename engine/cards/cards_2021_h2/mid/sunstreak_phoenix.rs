// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunstreak Phoenix {2}{R}{R}
//! Creature — Phoenix, 4/2
//!
//! Flying
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, you may pay {1}{R}. If you do, return this card
//! from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunstreakPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{R}")),
                if_then(
                    if_you_do(),
                    &put_onto_battlefield(&PutOnto {
                        objects: this(),
                        under: None,
                        tapped: true,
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
