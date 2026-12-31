// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Warlord {1}{B}
//! Creature — Dauthi Soldier, */1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Dauthi Warlord's power is equal to the number of creatures on the battlefield with shadow.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiWarlord
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::SHADOW),
        ]))))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("counts every creature with shadow, printed or gained, on either side")
                .interaction(&[Card::DauthiSlayer, Card::SoltariEmissary])
                .battlefield(
                    P0,
                    &[Card::DauthiWarlord, Card::SoltariEmissary, Card::Plains],
                )
                .battlefield(P1, &[Card::DauthiSlayer])
                .actions(&[
                    ME.pt(Card::DauthiWarlord, 2, 1),
                    ME.activates(Card::SoltariEmissary, 0),
                    Resolve,
                    ME.pt(Card::DauthiWarlord, 3, 1),
                ]),
        ];
}
