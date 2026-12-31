// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Warlord {1}{B}
//! Creature — Dauthi Soldier, */1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Dauthi Warlord's power is equal to the number of creatures on the battlefield with shadow.
// End of the generated card header.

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

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Dauthi Warlord counts creatures with shadow on both sides, itself included",
    )
    .battlefield(P0, &[Card::DauthiWarlord])
    .battlefield(P1, &[Card::DauthiWarlord, Prop::VanillaCreature])
    .then(&[ME.pt(Card::DauthiWarlord, 2, 1)])];
}
