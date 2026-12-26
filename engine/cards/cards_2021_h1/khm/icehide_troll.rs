// Generated from the card store by `just card header`: notes go below the end marker.
//! Icehide Troll {2}{G}
//! Snow Creature — Troll Warrior, 2/3
//!
//! {S}{S}: This creature gets +2/+0 and gains indestructible until end of turn. Tap it. (Damage and
//! effects that say "destroy" don't destroy it. {S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcehideTroll
    .abilities(&[
        Ability::activated(Cost::mana(mana("{S}{S}"))).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
