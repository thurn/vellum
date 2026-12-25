// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Vortex {3}{G}
//! Enchantment
//!
//! Whenever you cast a creature spell with power 5 or greater, discover X, where X is that spell's
//! mana value. (Exile cards from the top of your library until you exile a nonland card with that
//! mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest
//! on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// X is the mana value of the spell whose casting triggered the ability.
const X: Amount = Amount::ManaValue(Objects::TriggeredOn);
const DISCOVER: Effect = discover!(X);

pub static CARD: CardDef = Printed::MonstrousVortex
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::All(&[creature(), power_at_least(5)]),
    ))
    .effect(&DISCOVER)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VORTEX: &str = Card::MonstrousVortex;
    /// A creature spell with power 6 and mana value 6, so the Vortex discovers 6.
    const DREADMAW: &str = Card::ColossalDreadmaw;
    const FIELD: &[&str] = &[
        VORTEX,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];
    /// The land is exiled first, and the creature under it is the card discovered.
    const LIBRARY: &[&str] = &[Card::Island, Prop::Vanilla, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Monstrous Vortex casts the card it discovers")
            .interaction(&[DREADMAW])
            .hand(P0, &[DREADMAW])
            .battlefield(P0, FIELD)
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(DREADMAW),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Monstrous Vortex puts the card it discovers into the hand")
            .interaction(&[DREADMAW])
            .hand(P0, &[DREADMAW])
            .battlefield(P0, FIELD)
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(DREADMAW),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
    ];
}
