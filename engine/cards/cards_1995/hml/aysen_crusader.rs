// Generated from the card store by `just card header`: notes go below the end marker.
//! Aysen Crusader {2}{W}{W}
//! Creature — Human Knight, 2+*/2+*
//!
//! Aysen Crusader's power and toughness are each equal to 2 plus the number of Soldiers and
//! Warriors you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AysenCrusader
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Plus(
                2,
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Soldier),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Warrior),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
            ),
            &Amount::Plus(
                2,
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Soldier),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Warrior),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
            ),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
