// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraven, Proud Predator {1}{R}{G}
//! Legendary Creature — Human Warrior Villain, */4
//!
//! Vigilance
//! Top of the Food Chain — Kraven's power is equal to the greatest mana value among permanents you
//! control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KravenProudPredator
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Greatest(
            Stat::ManaValue,
            &permanents(yours()),
        ))],
    })])
    .flavor_words(&[FlavorWord::new(0, "Top of the Food Chain")])
    .card();
